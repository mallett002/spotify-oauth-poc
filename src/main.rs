use crate::services::{
    oauth_service::{OAuthState, authorize_user},
    pkce_service::Pkce,
    user_service::log_in,
};
// use axum::Router;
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
}

impl AppState {
    fn add_code(&self, c: &str) {
        self.oauth_state.lock().unwrap().oauth_code = Some(c.to_string());
    }
}

#[tokio::main]
async fn main() {
    log_in().await;


}
