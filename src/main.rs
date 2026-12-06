use axum::Router;
use crate::services::pkce_service:: {
    Pkce,
};

mod routers;
mod services;

/*
* module/file structure:
*
* crate {
*   services {
*       pkce_service
*   }
*   routers {
*       test_router 
*   }
* }
*
*/

#[tokio::main]
async fn main() {
    // generate pkce values
    let pixie: Pkce = Pkce::build();

    let app = Router::new().merge(routers::api_router());

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
