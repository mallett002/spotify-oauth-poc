use axum::{
    Router,
    routing::{get, put},
};

mod handlers;

pub fn router() -> Router<()> {
    Router::new()
        .route("/check", get(handlers::test)) // GET /test/check
        .route("/check", put(handlers::update_test)) // PUT /test/check
}

