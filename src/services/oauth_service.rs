use rand::distr::{Alphanumeric, SampleString};
use serde::{self, Serialize};
use serde_url_params;
use std::io::Error;

use crate::services::user_service::Session;

const CLIENT_ID: &'static str = "2c58119489634281a4bee00395e6ff7f";
const REDIRECT_URI: &'static str = "http://127.0.0.1:8080/callback";

pub fn build_state_token() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 128)
}

fn build_auth_url(state: &str, code_challenge: &str) -> String {
    let request = AuthCodeParams {
        client_id: String::from(CLIENT_ID),
        response_type: String::from("code"),
        redirect_uri: REDIRECT_URI,
        scope: String::from("user-read-private user-read-email"),
        state: state.to_string(),
        code_challenge_method: String::from("S256"),
        code_challenge: code_challenge.to_string(),
    };

    let url_params = serde_url_params::to_string(&request).unwrap();

    format!("https://accounts.spotify.com/authorize?{url_params}")
}

// trait to define behavior
pub trait BrowserAuthorizer {
    fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error>;
}

// struct to implement it
pub struct SpotifyBrowserAuthorizer;
impl BrowserAuthorizer for SpotifyBrowserAuthorizer {
    fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {
        let auth_url = build_auth_url(state, code_challenge);

        webbrowser::open(&auth_url)
    }
}

// inject in into interface & use through interface (ex service
pub struct BrowserAuthService<T: BrowserAuthorizer> {
    pub client: T,
}

impl<T: BrowserAuthorizer> BrowserAuthService<T> {
    // Create a new BrowserAuthService struct with a client that implements BrowserAuthorizer trait
    pub fn new(client: T) -> Self {
        Self { client }
    }

    pub fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {
        self.client.authorize_user(state, code_challenge)
    }
}

#[derive(Serialize)]
struct AuthCodeParams {
    client_id: String,
    response_type: String,
    redirect_uri: &'static str,
    state: String,
    scope: String,
    code_challenge_method: String,
    code_challenge: String,
}

pub async fn exchange_code_for_tokens(
    code: String,
    verifier: &str,
) -> Result<Session, reqwest::Error> {
    reqwest::Client::new()
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", REDIRECT_URI),
            ("client_id", CLIENT_ID),
            ("code_verifier", &verifier),
        ])
        .send()
        .await?
        .error_for_status()?
        .json::<Session>()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_should_build_oauth_state_with_new_state_token() {
        let state_token = build_state_token();

        assert_eq!(state_token.len(), 128);
    }

    #[test]
    fn should_build_auth_url() {
        let url = build_auth_url("test-state", "test-challenge");

        assert!(url.starts_with("https://accounts.spotify.com/authorize?"));
        assert!(url.contains("state=test-state"));
        assert!(url.contains("code_challenge=test-challenge"));
        assert!(url.contains("client_id="));
    }

    // TODO: tests for:
        // authorize_user
        // exchange_code_for_tokens
}
