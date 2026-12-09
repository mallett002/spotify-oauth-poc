use rand::distr::{Alphanumeric, SampleString};
use reqwest::Response;
use std::io::Error;

pub struct OAuthState {
    oauth_state_token: String,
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
//
// pub async fn authorize_user(client: &Client, url: &str) -> Result<ApiResponse, Error> {
//     let response = client
//         .get("https://accounts.spotify.com/authorize")
//         .header("User-Agent", "my-rust-app") // Many APIs require a User-Agent
//         .send()
//         .await?
//         .error_for_status()?; // Returns an Err on 4xx or 5xx status codes
//
//     let data = response.json::<ApiResponse>().await?;
//
//     println!("data: {}", data);
//
//     Ok(data)
// }

pub async fn authorize_user() -> Result<(), Error> {
    webbrowser::open("https://accounts.spotify.com/authorize")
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

