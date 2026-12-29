use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

use crate::{
    AppState,
    services::{oauth_service::exchange_code_for_tokens, user_service::Session},
};

#[derive(Deserialize)]
pub struct AuthCallback {
    code: String,
    state: String,
}

pub async fn callback_handler(
    State(app_state): State<Arc<AppState>>,
    Query(params): Query<AuthCallback>,
) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    // 1. if state doesn't match, abort
    if app_state
        .oauth_state_token
        .lock()
        .await
        .take() // replaces oauth_state_token with None for one-time use
        .unwrap_or(String::from(""))
        != params.state
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "state token does not match!" })),
        ));
    }

    // 2. exchange code for tokens
    let token_set: Session =
        match exchange_code_for_tokens(params.code, &app_state.pixie.verifier).await {
            Ok(tokens) => tokens,
            Err(e) => {
                eprintln!("token exchange failed: {}", e);

                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "error fetching tokens"})),
                ));
            }
        };

    // 3. store tokens in state
    *app_state.session.lock().await = Some(token_set);

    // 4. signal shutdown of server
    let _ = app_state.shutdown_tx.send(()).await;

    Ok(String::from("Successfully logged in"))
}

// TODO: tests
