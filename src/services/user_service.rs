use serde::Deserialize;
use thiserror::Error;
use tokio::net::TcpListener;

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
    listener: TcpListener,
) -> Result<(), LogInError> {
    let state_token = app_state.oauth_state_token.lock().await.clone().unwrap();
    let challenge = app_state.pixie.challenge.clone();

    let app = Router::new()
        .merge(routers::api_router())
        .with_state(Arc::clone(&app_state));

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
    use std::io::Error;
    use std::sync::Arc;
    use std::sync::Mutex;
    use tokio::sync::{mpsc, oneshot};

    // Create fake client that stubs out the authorize_user call (implements the BrowserAuthorizer trait)
    struct FakeClient {
        call_count: Mutex<u8>,
        state: Mutex<String>,
        code_challenge: Mutex<String>,
        browser_called_tx: Mutex<Option<oneshot::Sender<()>>>,
        shutdown_tx: mpsc::Sender<()>,
    }

    impl BrowserAuthorizer for FakeClient {
        fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {
            *self.call_count.lock().unwrap() += 1;
            *self.state.lock().unwrap() = state.to_string();
            *self.code_challenge.lock().unwrap() = code_challenge.to_string();

            // signal that authorize user has been called to open browser
            self.browser_called_tx
                .lock()
                .unwrap()
                .take()
                .unwrap()
                .send(())
                .unwrap();

            Ok(())
        }
    }

    struct TestSetup {
        app_state: Arc<AppState>,
        service: Arc<BrowserAuthService<FakeClient>>,
        listener: TcpListener,
        browser_called_rx: oneshot::Receiver<()>
    }

    async fn setup() -> TestSetup {
        let app_state = Arc::new(AppState::build());

        let (browser_called_tx, browser_called_rx) = oneshot::channel();

        let fake_client = FakeClient {
            call_count: Mutex::new(0),
            state: Mutex::new(String::from("")),
            code_challenge: Mutex::new(String::from("")),
            shutdown_tx: app_state.shutdown_tx.clone(),
            browser_called_tx: Mutex::new(Some(browser_called_tx)),
        };

        let service = Arc::new(BrowserAuthService::new(fake_client));

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

        TestSetup { app_state, service, listener, browser_called_rx }
    }

    #[tokio::test]
    async fn should_authorize_user_through_browser() {
        // Given
        let TestSetup { app_state, service, listener, browser_called_rx } = setup().await;

        let srvc = Arc::clone(&service);

        // When
        let login_task = tokio::spawn(async move {
            log_in(app_state, Arc::clone(&service), listener)
                .await
                .expect("log_in should succeed");
        });

        // Wait until browser authentication happens
        browser_called_rx.await.unwrap();

        // Signal shudown
        srvc.client.shutdown_tx.try_send(()).unwrap();

        // Verify completion
        login_task.await.expect("log_in should succeed");

        // Then
        assert_eq!(*srvc.client.call_count.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn should_start_local_web_server_for_oauth_callback() {
        let TestSetup { app_state, service, listener, browser_called_rx } = setup().await;

        let address = listener.local_addr().unwrap();
        let test_url = format!("http://{address}/test/check");

        let srvc = Arc::clone(&service);

        // When
        let login_task = tokio::spawn(async move {
            log_in(app_state, service, listener)
                .await
                .expect("log_in should succeed");
        });

        // Ensure authorize_user called
        browser_called_rx.await.unwrap();

        // Make api call to ensure server up
        let response = reqwest::get(test_url)
            .await
            .expect("server should be running");

        assert_eq!(response.status(), 200);

        // shutdown server - otherwise test will hang
        srvc.client.shutdown_tx.try_send(()).unwrap();

        login_task.await.expect("log_in should succeed");
    }
}
