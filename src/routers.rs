use axum::Router;

mod test_router;

pub fn api_router() -> Router<()> {
    Router::new().nest("/test", test_router::router()) // router for each domain (this is test domain)
}
