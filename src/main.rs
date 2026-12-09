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

    let server_handle = tokio::spawn(async {
        let app = Router::new().merge(routers::api_router());

        let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();

        // start local temporary webserver
        axum::serve(listener, app).await.unwrap();
    });

    let auth_handle = tokio::spawn(async {
        authorize_user().await;
    });

    tokio::join!(server_handle, auth_handle);
}
