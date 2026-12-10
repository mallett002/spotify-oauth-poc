use std::{thread, time::Duration};
use webbrowser;
use axum::Router;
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

#[tokio::main]
async fn main() {
    // generate pkce values
    let pixie: Pkce = Pkce::build();

    // Generate state value
    let oAuthState = OAuthState::build();

    let app = Router::new().merge(routers::api_router());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();

    // spin up local web server and use it when authorizing user concurrently
    tokio::join!(
        axum::serve(listener, app),
        authorize_user(&oAuthState.oauth_state_token, &pixie.challenge),
    );
}
