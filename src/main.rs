use std::sync::Arc;
use tokio::{
    net::TcpListener,
    sync::{Mutex, mpsc},
};

use crate::services::{
    oauth_service::{
        BrowserAuthService, ClientAuthorizer, SpotifyClientAuthorizer, SpotifyTokenService, SystemBrowser, TokenExchanger, build_state_token, SpotifyTokenClient
    },
    pkce_service::Pkce,
    user_service::{Session, log_in},
};

mod root_handlers;
mod routers;
mod services;

/*
* module/file structure:
*
* crate {
*   root_handlers
*   services {
*       pkce_service
*       oauth_service
*       user_service
*   }
*   routers {
*       test_router
*   }
* }
*
*/

struct AppState {
    pixie: Pkce,
    oauth_state_token: Mutex<Option<String>>,
    shutdown_tx: mpsc::Sender<()>,
    shutdown_rx: Mutex<mpsc::Receiver<()>>,
    session: Mutex<Option<Session>>,
    token_service: SpotifyTokenService,
}

impl AppState {
    pub fn build(token_service: SpotifyTokenService) -> Self {
        let pixie: Pkce = Pkce::build();
        let (shutdown_tx, shutdown_rx) = mpsc::channel(1);

        AppState {
            pixie,
            oauth_state_token: Mutex::new(Some(build_state_token())),
            shutdown_tx,
            shutdown_rx: Mutex::new(shutdown_rx),
            session: Mutex::new(None),
            token_service,
        }
    }
}

// TODO: - build out cli: logs user in. prompts user which operation to perform (eg. get profile, playlist etc)

async fn run_auth<T: ClientAuthorizer + Send + Sync + 'static>(
    app_state: Arc<AppState>,
    authorizer: T,
    listener: TcpListener,
) -> Result<(), Box<dyn std::error::Error>> {
    let browser_auth_service = Arc::new(BrowserAuthService::new(authorizer));

    log_in(
        Arc::clone(&app_state),
        Arc::clone(&browser_auth_service),
        listener,
    )
    .await?;

    println!("Session: {:?}", app_state.session.lock().await);

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token_service = SpotifyTokenService::new(Arc::new(SpotifyTokenClient{}));

    let app_state = Arc::new(AppState::build(token_service));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();

    run_auth(
        app_state,
        SpotifyClientAuthorizer::new(SystemBrowser {}),
        listener,
    )
    .await
}

#[cfg(test)]
mod main_tests {
    use super::*;
    use services::oauth_service::ClientAuthorizer;
    use std::io::Error;
    use std::sync::Mutex;
    use tokio::sync::oneshot;
    use async_trait::async_trait;

    struct FakeSpotifyAuthorizer {
        call_count: Arc<Mutex<u8>>,
        auth_complete_tx: Mutex<Option<oneshot::Sender<()>>>,
    }

    impl ClientAuthorizer for FakeSpotifyAuthorizer {
        fn authorize_user(&self, state: &str, _code_challenge: &str) -> Result<(), Error> {
            *self.call_count.lock().unwrap() += 1;

            // notifiy that authorize user completed
            self.auth_complete_tx
                .lock()
                .unwrap()
                .take()
                .unwrap()
                .send(())
                .unwrap();

            Ok(())
        }
    }

    struct FakeSpotifyClient;

    #[async_trait]
    impl TokenExchanger for FakeSpotifyClient {
        async fn exchange_code_for_tokens(
            &self,
            _code: &str,
            _verifier: &str,
        ) -> Result<Session, reqwest::Error> {
            Ok(Session {
                access_token: String::from("fake_access_token"),
                token_type: String::from("fake_token_type"), 
                scope: String::from("fake_scope"), 
                expires_in: 9999,
                refresh_token: String::from("fake_refresh_token"), 
            })            
        }
    }

    #[tokio::test]
    async fn should_create_initial_app_state() {
        let fake_client = FakeSpotifyClient {};
        let token_service = SpotifyTokenService::new(Arc::new(fake_client));

        let app_state = AppState::build(token_service);

        // pixie has verifier and challenge
        assert_eq!(app_state.pixie.verifier.len(), 128);
        assert_eq!(app_state.pixie.challenge.len(), 43);

        // state token exists
        let token = app_state.oauth_state_token.lock().await;
        assert!(token.is_some());
        assert_eq!(token.as_ref().unwrap().len(), 128);

        // shutdown_tx & rx
        app_state.shutdown_tx.send(()).await.unwrap();

        let msg = app_state.shutdown_rx.lock().await.recv().await;
        assert!(msg.is_some());

        // session
        assert!(app_state.session.lock().await.is_none());
    }

    #[tokio::test]
    async fn should_call_authorize_user() {
        let fake_client = FakeSpotifyClient {};
        let token_service = SpotifyTokenService::new(Arc::new(fake_client));

        let app_state = Arc::new(AppState::build(token_service));
        let app_state_for_shutdown = Arc::clone(&app_state);

        let call_count = Arc::new(Mutex::new(0));

        let (auth_complete_tx, auth_complete_rx) = oneshot::channel::<()>();

        let fake_client = FakeSpotifyAuthorizer {
            call_count: Arc::clone(&call_count),
            auth_complete_tx: Mutex::new(Some(auth_complete_tx)),
        };

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

        // call run_auth:
        // spins up server in background
        let auth_task = tokio::spawn(async move {
            let _ = run_auth(Arc::clone(&app_state), fake_client, listener).await;
        });

        // sync signal - authorize_user completed
        auth_complete_rx
            .await
            .expect("should have received auth complete notification");

        // tell server to shutdown
        app_state_for_shutdown.shutdown_tx.send(()).await.unwrap();

        // wait for auth_task to finish
        auth_task.await.unwrap();

        assert_eq!(*call_count.lock().unwrap(), 1);
    }
}
