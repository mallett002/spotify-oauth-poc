use tokio::sync::mpsc;

use crate::{
    AppState, routers,
    services::{
        oauth_service::{OAuthState, OAuthTokenSet, authorize_user},
        pkce_service::Pkce,
    },
};

use axum::Router;
use std::sync::{Arc, Mutex};

pub struct LogInError {
    message: String,
}

pub async fn log_in() -> Result<(), LogInError> {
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

    let browser_task = tokio::spawn(async move {
        if let Err(e) = authorize_user(&state_token, &challenge).await {
            let msg = format!("browser open failed: {e}");

            eprintln!("{msg}");
            let _ = shutdown_tx_for_browser.send(()).await;
            
            return Err(LogInError {message: msg});
        }

        Ok(())
    });

    // spin up local web server and use it when authorizing user concurrently
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown_rx.recv().await;
        })
        .await
        .unwrap();

    match browser_task.await {
        Ok(result) => result?,
        Err(e) => return Err(LogInError { message: format!("browswer task failed: {e}") }),
    }

    Ok(())

    // // get token for use
    // let token = {
    //     let guard = app_state.oauth_state.lock().unwrap();
    //     guard.session.as_ref().map(|s| s.access_token.clone())
    // };
    //
    // println!("access_token: {:?}", token.unwrap());
}
