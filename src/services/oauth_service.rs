use rand::distr::{Alphanumeric, SampleString};
use serde::{self, Serialize};
use serde_url_params;
use std::io::Error;
use std::pin::Pin;
use std::sync::Arc;
use async_trait::async_trait;

use crate::services::user_service::Session;

const CLIENT_ID: &'static str = "2c58119489634281a4bee00395e6ff7f";
const REDIRECT_URI: &'static str = "http://127.0.0.1:8080/callback";

pub fn build_state_token() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 128)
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

/*
    BrowserAuthService {
        new(client: T) -> BrowserAuthService

        client: ( SpotifyClientAuthorizer (T: ClientAuthorizer) ) {
            fn authorize_user

            browser: SystemBrowser (B: BrowserOpener) {
                fn open
            }
        }

    }
*/

// Browser open functionality ---------------------------------------------------------------------
// trait to define behavior - open browser
pub trait BrowserOpener {
    fn open(&self, auth_url: &str) -> Result<(), Error>;
}

// struct that implements the trait (client)
pub struct SystemBrowser;

impl BrowserOpener for SystemBrowser {
    fn open(&self, auth_url: &str) -> Result<(), Error> {
        webbrowser::open(auth_url)
    }
}

// service struct to wrap it
pub struct SpotifyClientAuthorizer<B: BrowserOpener> {
    browser: B,
}

// authorize user functionality ------------------------------------------------------------------
// trait to define behavior
pub trait ClientAuthorizer {
    fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error>;
    // async fn exchange_code_for_tokens(&self, code: String, verifier: &str) -> Result<Session, reqwest::Error>;
}

// When creating the SpotifyClientAuthorizer (client), give it a browser (for the open functionality)
impl<B: BrowserOpener> SpotifyClientAuthorizer<B> {
    pub fn new(browser: B) -> Self {
        SpotifyClientAuthorizer { browser }
    }
}

impl<B: BrowserOpener> ClientAuthorizer for SpotifyClientAuthorizer<B> {
    fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {
        let auth_url = build_auth_url(state, code_challenge);

        self.browser.open(&auth_url)
    }
}

// inject in into interface & use through interface (ex service
pub struct BrowserAuthService<T: ClientAuthorizer> {
    pub client: T,
}

impl<T: ClientAuthorizer> BrowserAuthService<T> {
    // Create a new BrowserAuthService struct with a client that implements ClientAuthorizer trait
    pub fn new(client: T) -> Self {
        Self { client }
    }

    pub fn authorize_user(&self, state: &str, code_challenge: &str) -> Result<(), Error> {
        self.client.authorize_user(state, code_challenge)
    }
}

// Token Exchange --------------------------------------------------------------------------------
// TODO: try putting in mod?
/*
    SpotifyTokenService {
        client: SpotifyTokenClient implements TokenExchanger {
            pub fn exchange_code_for_tokens
        }
    }
*/

// Trait to define behabior
#[async_trait]
pub trait TokenExchanger: Send + Sync {
    async fn exchange_code_for_tokens(
        &self,
        code: &str,
        verifier: &str,
    ) -> Result<Session, reqwest::Error>;
}

// Struct to implement
pub struct SpotifyTokenClient;

#[async_trait]
impl TokenExchanger for SpotifyTokenClient {
    async fn exchange_code_for_tokens(
        &self,
        code: &str,
        verifier: &str,
    ) -> Result<Session, reqwest::Error> {
    reqwest::Client::new()
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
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
}

// Service that wraps it
pub struct SpotifyTokenService {
    pub client: Arc<dyn TokenExchanger>
}

impl SpotifyTokenService {
    pub fn new(client: Arc<dyn TokenExchanger>) -> Self {
        Self { client }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::rc::Rc;

    struct OpenCall {
        url: String,
    }

    struct FakeBrowser {
        calls: Rc<Mutex<Vec<OpenCall>>>
    }

    impl BrowserOpener for FakeBrowser {
        fn open(&self, auth_url: &str) -> Result<(), Error> {
            self.calls.lock().unwrap().push(OpenCall { url: auth_url.to_string() });

            Ok(())
        }
    }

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

    #[test]
    fn should_have_browser_for_open_with_auth_url() {
        // Given
        let calls = Rc::new(Mutex::new(vec![]));
        let calls_for_assert = Rc::clone(&calls);
        let browser = FakeBrowser{calls};
        let client = SpotifyClientAuthorizer::new(browser);
        let service = BrowserAuthService::new(client);

        let state = "test-state";
        let code_challenge = "test-challenge";

        // When
        service.authorize_user(state, code_challenge).expect("authorize_user call should succeed");

        // Then
        let open_calls = calls_for_assert.lock().unwrap();
        assert_eq!(open_calls.len(), 1);

        // let open_call = *&open_calls.get(0).expect("open calls should contain one call");
        let open_call = open_calls.first().unwrap();
        assert!(open_call.url.contains("state=test-state"));
        assert!(open_call.url.contains("code_challenge=test-challenge"));
    }
}
