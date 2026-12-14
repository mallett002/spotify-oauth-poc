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
    services::oauth_service::{OAuthState, OAuthTokenSet, exchange_code_for_tokens},
};

#[derive(Deserialize)]
pub struct AuthCallback {
    code: String,
    state: String,
}

pub async fn callback_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<AuthCallback>,
) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    println!("/callback called!!!!!!!!!!!!!!");

    if state.oauth_state.lock().unwrap().oauth_state_token != params.state {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "state token does not match!" })),
        ));
    }

    let token_set: OAuthTokenSet = match exchange_code_for_tokens(params.code, &state.pixie.verifier).await {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("token exchange failed: {}", e);

            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "error fetching tokens"})),
            ));
        },
    };

    // TODO: add tokens to app state
    println!("{:?}", token_set);

    Ok(String::from("Successfully logged in"))
}
