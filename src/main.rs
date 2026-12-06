use axum::Router;

mod routers;

/*
* module/file structure:
*
* crate {
*   routers {
*       test_router {
*           fn root()
*           fn update_root()
*       }
*   }
* }
*
*/

#[tokio::main]
async fn main() {
    // prompt user to log in
    // generate pkce values

    let app = Router::new().merge(routers::api_router());

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
