use std::{panic, sync::Arc};
use tokio::sync::{Mutex, mpsc};

use crate::services::{
    oauth_service::OAuthState,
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
    oauth_state: Mutex<OAuthState>,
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
            oauth_state: Mutex::new(OAuthState::build()),
            shutdown_tx,
            shutdown_rx: Mutex::new(shutdown_rx),
            session: Mutex::new(None),
        }
    }

    async fn add_code(&self, c: &str) {
        self.oauth_state.lock().await.oauth_code = Some(c.to_string());
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // setup top-level app state
    let app_state = Arc::new(AppState::build());

    log_in(Arc::clone(&app_state)).await?;

    println!("Session: {:?}", app_state.session.lock().await);

    Ok(())
}
