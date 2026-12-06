use sha2::{Digest, Sha256};
use rand::distr::{Alphanumeric, SampleString};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

fn build_verifier() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 128)
}

fn build_challenge(verifier: &str) -> String {
    let hash_bytes = Sha256::digest(verifier.as_bytes());

    URL_SAFE_NO_PAD.encode(hash_bytes)
}

impl Pkce {
    pub fn build() -> Pkce {
        let verifier: String = build_verifier();
        let challenge: String = build_challenge(&verifier);

        Pkce {
            verifier,
            challenge,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_should_make_new_pkce_values() {
        let pixie = Pkce::build();

        assert_eq!(pixie.verifier.len(), 128);

        // verifier: string
        // challenge: verifier -> sha256_hash -> base64

        // Assert challenge comes from verifier:
        // decode challenge
        let decoded = URL_SAFE_NO_PAD.decode(pixie.challenge.as_bytes()).unwrap();

        // hash the verifier again (can't unhash it)
        let hashed_verifier = Sha256::digest(pixie.verifier.as_bytes());

        // decoded challenge should equal the hashed verifier
        assert_eq!(decoded.as_slice(), hashed_verifier.as_slice());
    }

    #[test]
    fn build_should_generate_unique_values() {
        let first = Pkce::build();
        let second = Pkce::build();

        assert_ne!(first.verifier, second.verifier);
    }
}
