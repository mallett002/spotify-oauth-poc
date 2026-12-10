use axum::extract::Query;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AuthCallback {
    code: String,
    state: String,
}

pub async fn callback_handler(params: Query<AuthCallback>) -> String {
    let result = format!("Received code: {}\n, state: {}", params.code, params.state);

    println!("{result}");

    result
}
