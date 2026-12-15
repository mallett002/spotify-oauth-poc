use crate::services::{
    oauth_service::{OAuthState, authorize_user},
    pkce_service::Pkce,
};
use axum::Router;
use std::sync::{Arc, Mutex};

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

    let app_state = Arc::new(AppState {
        pixie,
        oauth_state: Mutex::new(oauth_state),
    });

    let app = Router::new()
        .merge(routers::api_router())
        .with_state(Arc::clone(&app_state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();

    // spin up local web server and use it when authorizing user concurrently
    let handle = tokio::join!(
        axum::serve(listener, app),
        authorize_user(&state_token, &challenge),
    );

    let the_state = Arc::clone(&app_state);

    println!("token: {}", the_state.oauth_state.lock().unwrap().session.as_ref().unwrap().access_token);
}
