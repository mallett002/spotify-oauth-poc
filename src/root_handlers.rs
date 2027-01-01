use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

use crate::{
    AppState,
    services::{oauth_service::{ SpotifyClientAuthorizer, SystemBrowser, BrowserAuthService }, user_service::Session},
};

#[derive(Deserialize)]
pub struct AuthCallback {
    code: String,
    state: String,
}

pub async fn callback_handler(
    State(app_state): State<Arc<AppState>>,
    Query(params): Query<AuthCallback>,
) -> Result<String, (StatusCode, Json<serde_json::Value>)> {
    // 1. if state doesn't match, abort
    if app_state
        .oauth_state_token
        .lock()
        .await
        .take() // replaces oauth_state_token with None for one-time use
        .unwrap_or(String::from(""))
        != params.state
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "state token does not match!" })),
        ));
    }

    // // 2. exchange code for tokens
    // let client = SpotifyClientAuthorizer::new(SystemBrowser {});
    // let service = BrowserAuthService::new(client);

    // let token_set = app_state.token_service.client.exchange_code_for_tokens(params.code.as_str(), &app_state.pixie.verifier).await;
    let token_set = match app_state.token_service.client.exchange_code_for_tokens(&params.code, &app_state.pixie.verifier).await {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("token exchange failed: {}", e);

            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "error fetching tokens"})),
            ));
        }
    };

    // 3. store tokens in state
    *app_state.session.lock().await = Some(token_set);

    // // 4. signal shutdown of server
    let _ = app_state.shutdown_tx.send(()).await;

    Ok(String::from("Successfully logged in"))
}

#[cfg(test)]
mod root_handlers_tests {
    use super::*;
    use crate::services::oauth_service::{SpotifyTokenService, TokenExchanger};
    use async_trait::async_trait;
    std::cell::RefCell;

    struct TestSetup {
        app_state: State<Arc<AppState>>,
        params: Query<AuthCallback>,
    }

    struct ExchangeCall {
        code: String,
        verifier: String,
    }

    struct FakeSpotifyClient {
        call_count: u32,
        exchange_calls: RefCell<Vec<ExchangeCall>>,
    }

    // Left off: maybe good now for the happy path test?
    #[async_trait]
    impl TokenExchanger for FakeSpotifyClient {
        async fn exchange_code_for_tokens(
            &self,
            code: &str,
            verifier: &str,
        ) -> Result<Session, reqwest::Error> {
            self.exchange_calls.push(ExchangeCall{
                code: String::from(code),
                verifier: String::from(verifier),
            });

            Ok(Session {
                access_token: String::from("fake_access_token"),
                token_type: String::from("fake_token_type"), 
                scope: String::from("fake_scope"), 
                expires_in: 9999,
                refresh_token: String::from("fake_refresh_token"), 
            })            
        }
    }

    async fn setup() -> TestSetup {
        let fake_client = FakeSpotifyClient {
            call_count: 0,
            exchange_calls: Vec::new(),
        };

        let token_service = SpotifyTokenService::new(Arc::new(fake_client));

        let app_state = State(Arc::new(AppState::build(token_service)));

        let params = Query(AuthCallback {
            state: app_state.oauth_state_token.lock().await.clone().unwrap(),
            code: String::from("fake-code"),
        });

        TestSetup {
            app_state,
            params,
        }
    }

    // #[tokio::test]
    // async fn should_return_bad_request_if_state_doesnt_match() {
    //     let app_state = State(Arc::new(AppState::build()));
    //
    //     let auth_callback = AuthCallback {
    //         state: String::from("fake-state"),
    //         code: String::from("fake-code"),
    //     };
    //     let parms = Query(auth_callback);
    //
    //     match callback_handler(app_state, parms).await {
    //         Ok(_) => panic!("should have returned bad request"),
    //         Err(err) => {
    //             let (status_code, _json_result) = err;
    //             assert_eq!(status_code, StatusCode::BAD_REQUEST);
    //         },
    //     }
    // }

    #[tokio::test]
    async fn should_exchange_code_for_tokens() {
        let TestSetup { app_state, params } = setup().await;

        // let app_state = State(Arc::new(AppState::build()));

        let other_state = Arc::clone(&app_state);

        // let auth_callback = AuthCallback {
        //     state: app_state.oauth_state_token.lock().await.clone().unwrap(),
        //     code: String::from("fake-code"),
        // };
        // let parms = Query(auth_callback);

        match callback_handler(app_state, params).await {
            Ok(success_message) => {
                // wait for signal to shutdown server
                other_state.shutdown_rx.lock().await.recv().await;

                assert_eq!(success_message, String::from("Successfully logged in"));
            },
            Err(_) => {
                panic!("callback_handler should have succeeded");
            },
        }
    }
}
