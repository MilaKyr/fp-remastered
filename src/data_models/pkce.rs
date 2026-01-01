use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::errors::SSOError;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub(crate) enum PKCEMethod {
    #[default]
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "s256")]
    S256
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub struct PKCE {
    pub(crate) challenge: String,
    pub(crate) method: PKCEMethod,
}


impl PKCE {
    pub fn verify(&self, code_verifier: &String) -> Result<(), SSOError> {
        let is_match = match self.method {
            PKCEMethod::Plain => code_verifier == &self.challenge,
            PKCEMethod::S256 => {
                let hash = Sha256::digest(code_verifier);
                base64_url::encode(&hash) == self.challenge
            }
        };
        if !is_match {
            return Err(SSOError::InvalidClient);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_plain_pkce() {
        let challenge= "plain_challenge".to_string();
        let pkce = PKCE {
            challenge: challenge.clone(),
            method: PKCEMethod::Plain,
        };
        assert!(pkce.verify(&challenge).is_ok());
    }

    #[test]
    fn test_verify_plain_pkce_fails() {
        let challenge= "plain_challenge".to_string();
        let other_challenge= "other_plain_challenge".to_string();
        let pkce = PKCE {
            challenge: challenge.clone(),
            method: PKCEMethod::Plain,
        };
        assert!(pkce.verify(&other_challenge).is_err());
    }

    #[test]
    fn test_verify_s256_pkce() {
        let original= "plain_challenge".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let pkce = PKCE {
            challenge: challenge.clone(),
            method: PKCEMethod::S256,
        };
        assert!(pkce.verify(&original).is_ok());
    }

    #[test]
    fn test_verify_s256_pkce_fails() {
        let original= "plain_challenge".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let other_challenge= "other_plain_challenge".to_string();
        let pkce = PKCE {
            challenge: challenge.clone(),
            method: PKCEMethod::S256,
        };

        assert!(pkce.verify(&other_challenge).is_err());
    }
}
