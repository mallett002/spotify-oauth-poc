use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

use crate::{AppState, services::oauth_service::OAuthState};

#[derive(Deserialize)]
pub struct AuthCallback {
    code: String,
    state: String,
}

pub async fn callback_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<AuthCallback>,
) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    if state.oauth_state.lock().unwrap().oauth_state_token != params.state {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "state token does not match!" })),
        ));
    }

    // TODO: Instead of storing code in app_state, just immediately call to exchange it
    // Get response back and store tokens in app state
    state.clone().add_code(&params.code);

    Ok(String::from("Ok: State code matches"))
}
