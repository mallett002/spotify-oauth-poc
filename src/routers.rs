use axum::{
    Router,
    routing::{get},
};
use std::sync::Arc;
use crate::root_handlers;
use crate::AppState;

mod test_router;

pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/callback", get(root_handlers::callback_handler))
        .nest("/test", test_router::router()) // router for each domain (this is test domain)
}
