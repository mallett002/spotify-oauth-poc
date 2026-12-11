use std::{thread, time::Duration};
use webbrowser;
use axum::{
    extract::State,
    Router,
};
use std::sync::Arc;
use crate::services::{
    pkce_service:: {
        Pkce,
    },
    oauth_service:: {
        OAuthState,
        authorize_user,
    }
};

mod routers;
mod services;
mod root_handlers;

/*
* module/file structure:
*
* crate {
*   services {
*       pkce_service
*   }
*   routers {
*       test_router 
*   }
* }
*
*/

struct AppState {
    pixie: Pkce,
    oauth_state: OAuthState,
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
        oauth_state,
    });

    let app = Router::new()
        .merge(routers::api_router())
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();

    // spin up local web server and use it when authorizing user concurrently
    tokio::join!(
        axum::serve(listener, app),
        authorize_user(&state_token, &challenge),
    );
}
