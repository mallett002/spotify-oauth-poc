use rand::distr::{Alphanumeric, SampleString};
use reqwest::{RequestBuilder, Response};
use serde::{self, Serialize, Deserialize};
use serde_url_params;
use std::io::Error;

const CLIENT_ID: &'static str = "2c58119489634281a4bee00395e6ff7f";
const REDIRECT_URI: &'static str = "http://127.0.0.1:8080/callback";

pub struct OAuthState {
    pub oauth_state_token: String,
    pub oauth_code: Option<String>,
    pub session: Option<OAuthTokenSet>,
}

impl OAuthState {
    pub fn build() -> Self {
        OAuthState {
            oauth_state_token: Alphanumeric.sample_string(&mut rand::rng(), 128),
            oauth_code: None,
            session: None,
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct OAuthTokenSet {
    pub access_token: String,
    pub token_type: String,
    pub scope: String,
    pub expires_in: u32,
    pub refresh_token: String,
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

pub async fn authorize_user(state: &str, code_challenge: &str) -> Result<(), Error> {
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

    webbrowser::open(format!("https://accounts.spotify.com/authorize?{url_params}").as_str())
}

pub async fn exchange_code_for_tokens(code: String, verifier: &str) -> Result<OAuthTokenSet, reqwest::Error> {
    let client = reqwest::Client::new();

    let response = client
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", REDIRECT_URI),
            ("client_id", CLIENT_ID),
            ("code_verifier", &verifier),
        ])
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
        eprintln!("error calling api to get tokens");

        panic!("panicking...");
    }

    let tokens: OAuthTokenSet = serde_json::from_str(&body).unwrap();

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_should_build_oauth_state_with_new_state_token() {
        let state = OAuthState::build();

        assert_eq!(state.oauth_state_token.len(), 128);
    }
}
