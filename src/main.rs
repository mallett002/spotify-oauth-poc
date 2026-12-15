use crate::services::{
    oauth_service::{OAuthState, authorize_user},
    pkce_service::Pkce,
};
use axum::Router;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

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
*   }
*   routers {
*       test_router
*   }
* }
*
*/

struct AppState {
    pixie: Pkce,
    oauth_state: Mutex<OAuthState>,
    shutdown_tx: mpsc::Sender<()>,
}

impl AppState {
    fn add_code(&self, c: &str) {
        self.oauth_state.lock().unwrap().oauth_code = Some(c.to_string());
    }
}

#[tokio::main]
async fn main() {
    // generate pkce values
    let pixie: Pkce = Pkce::build();

    // Generate state value
    let oauth_state = OAuthState::build();

    let state_token = oauth_state.oauth_state_token.clone();
    let challenge = pixie.challenge.clone();

    // Create channel for signaling shutdown of server
    let (shutdown_tx, mut shutdown_rx) = mpsc::channel(1);

    // setup server
    let app_state = Arc::new(AppState {
        pixie,
        oauth_state: Mutex::new(oauth_state),
        shutdown_tx,
    });

    let app = Router::new()
        .merge(routers::api_router())
        .with_state(Arc::clone(&app_state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();

    // authorize user through browser - if fails, signal shutdown for server
    let shutdown_tx_for_browser = app_state.shutdown_tx.clone();
    tokio::spawn(async move {
        if let Err(e) = authorize_user(&state_token, &challenge).await {
            eprintln!("browser open failed: {e}");
            let _ = shutdown_tx_for_browser.send(()).await;
        }
    });

    // spin up local web server and use it when authorizing user concurrently
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown_rx.recv().await;
        })
        .await
        .unwrap();

    // get token for use
    let token = {
        let guard = app_state.oauth_state.lock().unwrap();
        guard.session.as_ref().map(|s| s.access_token.clone())
    };

    println!("access_token: {:?}", token.unwrap());
}
