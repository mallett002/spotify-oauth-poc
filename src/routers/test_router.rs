use crate::AppState;
use axum::{
    Router,
    routing::{get, put},
};
use std::sync::Arc;

mod handlers;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/check", get(handlers::test)) // GET /test/check
        .route("/check", put(handlers::update_test)) // PUT /test/check
}
