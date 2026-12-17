use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

use crate::services::{
    oauth_service::build_state_token,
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
    oauth_state_token: Option<String>,
    shutdown_tx: mpsc::Sender<()>,
    shutdown_rx: Mutex<mpsc::Receiver<()>>,
    session: Mutex<Option<Session>>,
}

impl AppState {
    pub fn build() -> Self {
        let pixie: Pkce = Pkce::build();
        let (shutdown_tx, shutdown_rx) = mpsc::channel(1);

        AppState {
            pixie,
            oauth_state_token: build_state_token(),
            shutdown_tx,
            shutdown_rx: Mutex::new(shutdown_rx),
            session: Mutex::new(None),
        }
    }
}

// WIP: removing OAuthState and just having oauth_state_token at root of app state
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // setup top-level app state
    let app_state = Arc::new(AppState::build());

    log_in(Arc::clone(&app_state)).await?;

    println!("Session: {:?}", app_state.session.lock().await);

    // TODO: trying to remove (with take()) the state token from app_state (for one-time use)
    println!("State: {:?}", app_state.oauth_state_token.as_ref().unwrap());

    Ok(())
}
