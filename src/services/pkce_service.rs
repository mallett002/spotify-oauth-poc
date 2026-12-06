pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

fn build_verifier() -> String {
    String::from("verifier")
}

fn build_challenge(_verifier: &str) -> String {
    String::from("challenge")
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

        assert_eq!(pixie.verifier, String::from("verifier"));
        assert_eq!(pixie.challenge, String::from("challenge"));
    }
}
