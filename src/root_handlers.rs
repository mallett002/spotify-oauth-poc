use axum::extract::Query;
use axum::extract::State;
use serde::Deserialize;
use std::sync::Arc;

use crate::AppState;

#[derive(Deserialize)]
pub struct AuthCallback {
    code: String,
    state: String,
}

pub async fn callback_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<AuthCallback>,
) -> String {
    let result = format!("Received code: {}\n, state: {}", params.code, params.state);

    println!("{result}");

    if state.oauth_state.oauth_state_token != params.state {
        // throw bad request or something, probably don't panic
        panic!("state does not match!");
    }

    result
}
