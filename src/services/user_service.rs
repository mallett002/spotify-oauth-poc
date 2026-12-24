use serde::Deserialize;
use thiserror::Error;

use crate::{
    AppState, routers,
    services::oauth_service::{BrowserAuthService, BrowserAuthorizer},
};

use axum::Router;
use std::sync::Arc;

#[derive(Debug, Error)]
pub enum LogInError {
    #[error("OAuth request failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("login task failed: {0}")]
    Task(#[from] tokio::task::JoinError),
}

#[derive(Deserialize, Debug)]
pub struct Session {
    pub access_token: String,
    pub token_type: String,
    pub scope: String,
    pub expires_in: u32,
    pub refresh_token: String,
}

pub async fn log_in <T: BrowserAuthorizer + Send + Sync + 'static>(
    app_state: Arc<AppState>,
    browser_auth_service: Arc<BrowserAuthService<T>>,
) -> Result<(), LogInError> {
    let state_token = app_state.oauth_state_token.lock().await.clone().unwrap();
    let challenge = app_state.pixie.challenge.clone();

    // let app = Router::new()
    //     .merge(routers::api_router())
    //     .with_state(Arc::clone(&app_state));

    // let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;

    // authorize user through browser - if fails, signal shutdown for server
    let shutdown_tx_for_browser = app_state.shutdown_tx.clone();

    let browser_task = tokio::spawn(async move {
        match browser_auth_service.authorize_user(&state_token, &challenge) {
            Ok(()) => Ok(()),
            Err(e) => {
                eprintln!("browser open failed: {e}");
                let _ = shutdown_tx_for_browser.send(()).await;
                Err(LogInError::Io(e))
            }
        }
    });

    // spin up local web server and use it when authorizing user concurrently
    // axum::serve(listener, app)
    //     .with_graceful_shutdown(async move {
    //         app_state.shutdown_rx.lock().await.recv().await;
    //     })
    //     .await
    //     .unwrap();

    match browser_task.await {
        Ok(result) => result?,
        Err(e) => return Err(LogInError::Task(e)),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::io::Error;
    use std::sync::Mutex;

    #[tokio::test]
    async fn should_authorize_user_through_browser() {
        // Given
        let app_state = Arc::new(AppState::build());

        struct FakeClient {
            call_count: Mutex<u8>,
            state: Mutex<String>,
            code_challenge: Mutex<String>,
        }

        impl BrowserAuthorizer for FakeClient {
            fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {

                *self.call_count.lock().unwrap() += 1;
                *self.state.lock().unwrap() = state.to_string();
                *self.code_challenge.lock().unwrap() = code_challenge.to_string();
                Ok(())
            }
        }

        let fake_client = FakeClient {
            call_count: Mutex::new(0),
            state: Mutex::new(String::from("")),
            code_challenge: Mutex::new(String::from("")),
        };

        let service = Arc::new(BrowserAuthService::new(fake_client));

        // When
        match log_in(app_state, Arc::clone(&service)).await {
            Ok(_) => {
                // Then
                assert_eq!(*service.client.call_count.lock().unwrap(), 1);
            }
            Err(e) => {
                panic!("log_in failed with error: {}", e);
            }
        }
    }
}
