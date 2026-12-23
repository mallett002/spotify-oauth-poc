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

pub async fn log_in<T: BrowserAuthorizer + Send + Sync + 'static>(
    app_state: Arc<AppState>,
    browser_auth_service: Arc<BrowserAuthService<T>>,
) -> Result<(), LogInError> {
    let state_token = app_state.oauth_state_token.lock().await.clone().unwrap();
    let challenge = app_state.pixie.challenge.clone();

    let app = Router::new()
        .merge(routers::api_router())
        .with_state(Arc::clone(&app_state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;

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
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            app_state.shutdown_rx.lock().await.recv().await;
        })
        .await
        .unwrap();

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

    #[tokio::test]
    async fn should_authorize_user_through_browser() {
        let app_state = Arc::new(AppState::build());

        // TODO: refcell?
        struct FakeClient {
            call_count: u8,
        }

        impl BrowserAuthorizer for FakeClient {
            fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {
                self.call_count += 1;
                Ok(())
            }
        }

        let service = BrowserAuthService::new(FakeClient);

        match log_in(app_state).await {
            Ok(_) => {}
            Err(e) => {
                panic!("failed: {}", e);
            }
        }
    }
}
