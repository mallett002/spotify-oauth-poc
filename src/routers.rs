use axum::{
    Router,
    routing::{get},
};

use crate::root_handlers;

mod test_router;


pub fn api_router() -> Router<()> {
    Router::new()
        .route("/callback", get(root_handlers::callback_handler))
        .nest("/test", test_router::router()) // router for each domain (this is test domain)
}
