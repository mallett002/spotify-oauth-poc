use rand::distr::{Alphanumeric, SampleString};
use reqwest::Response;
use std::io::Error;
use serde_url_params;
use serde::{self, Serialize};

const CLIENT_ID: &str = "2c58119489634281a4bee00395e6ff7f";

pub struct OAuthState {
    pub oauth_state_token: String,
}

impl OAuthState {
    pub fn build() -> Self {
        OAuthState { 
            oauth_state_token: Alphanumeric.sample_string(&mut rand::rng(), 128)
        }
    }
}

// #[derive(Deserialize, Debug)]
// struct ApiResponse {
//     id: u32,
//     title: String,
// }

#[derive(Serialize)]
struct AuthCodeParams {
    client_id: String,
    response_type: String,
    redirect_uri: String,
    state: String,
    code_challenge_method: String,
    code_challenge: String,
}


 //    response_type: "code",
 //    redirect_uri: redirectUri,
 //    state,
 //    code_challenge_method: "S256",
 //    code_challenge: await sha256Base64Url(verifier),
 //  });
 //  if (SCOPES) params.set("scope", SCOPES);
    
// const params =  {
//   response_type: 'code',
//   client_id: clientId,
//   scope,
//   code_challenge_method: 'S256',
//   code_challenge: codeChallenge,
//   redirect_uri: redirectUri,
// }

pub async fn authorize_user(state: &str, code_challenge: &str) -> Result<(), Error> {
    let request = AuthCodeParams {
        client_id: String::from(CLIENT_ID),
        response_type: String::from("code"),
        redirect_uri: String::from("http://127.0.0.1:8080/callback"),
        state: state.to_string(),
        code_challenge_method: String::from("S256"),
        code_challenge: code_challenge.to_string(),
    };

    let url_params = serde_url_params::to_string(&request).unwrap();

    webbrowser::open(format!("https://accounts.spotify.com/authorize?{url_params}").as_str())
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

