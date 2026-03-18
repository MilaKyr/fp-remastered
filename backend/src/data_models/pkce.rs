use crate::errors::SSOError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub enum PKCEMethod {
    #[default]
    #[serde(alias = "S256")]
    S256,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub struct PKCE {
    pub code_challenge: String,
    pub code_challenge_method: PKCEMethod,
}

impl PKCE {
    pub fn verify(&self, code_verifier: &String) -> Result<(), SSOError> {
        if code_verifier.len() < 16 {
            return Err(SSOError::InvalidRequest);
        }
        let is_match = match self.code_challenge_method {
            PKCEMethod::S256 => {
                let hash = Sha256::digest(code_verifier);
                base64_url::encode(&hash) == self.code_challenge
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
    fn test_verify_s256_pkce() {
        let original = "plain_challenge_1234567".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let pkce = PKCE {
            code_challenge: challenge.clone(),
            code_challenge_method: PKCEMethod::S256,
        };
        assert!(pkce.verify(&original).is_ok());
    }

    #[test]
    fn test_verify_s256_pkce_fails() {
        let original = "plain_challenge_1234567".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let other_challenge = "other_plain_challenge".to_string();
        let pkce = PKCE {
            code_challenge: challenge.clone(),
            code_challenge_method: PKCEMethod::S256,
        };

        assert!(pkce.verify(&other_challenge).is_err());
    }

    #[test]
    fn test_verify_s256_too_short() {
        let original = "abc".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let pkce = PKCE {
            code_challenge: challenge.clone(),
            code_challenge_method: PKCEMethod::S256,
        };
        assert!(pkce.verify(&original).is_err());
    }
}
