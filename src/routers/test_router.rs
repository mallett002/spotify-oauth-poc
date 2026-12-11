use std::sync::Arc;
use axum::{
    Router,
    routing::{get, put},
};
use crate::AppState;

mod handlers;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/check", get(handlers::test)) // GET /test/check
        .route("/check", put(handlers::update_test)) // PUT /test/check
}

