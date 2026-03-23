use crate::errors::SSOError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use utoipa::ToSchema;

/**
PKCE code challenge method. Only S256 is defined
*/
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub enum PKCEMethod {
    #[default]
    #[serde(alias = "S256")]
    S256,
}

/**
PKCE, contains code challenge abd code challenge method
*/
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub struct PKCE {
    pub code_challenge: String,
    pub code_challenge_method: PKCEMethod,
}

impl PKCE {
    /// verifies if code_verifier matched the saved code challenge
    /// when transformed with code challenge method
    /// * `code_verifier` - code verifier sent in /token endpoint
    /// If fails, returns InvalidClient error
    pub fn verify(&self, code_verifier: &String) -> Result<(), SSOError> {
        // if code verifier is short, return error
        // Code verifier must be minimum 43 characters long
        // https://datatracker.ietf.org/doc/html/rfc7636
        if code_verifier.len() < 43 {
            return Err(SSOError::InvalidRequest);
        }
        // check after applying SHA256 and by encoding to base64 url, the
        // code verifier is identical to code challenge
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
        let original = "xWbeysN3C5LiX63px9i0JJoAl90N7BBP14QUa8kLIeI28ETjFedv9QBl".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let pkce = PKCE {
            code_challenge: challenge.clone(),
            code_challenge_method: PKCEMethod::S256,
        };
        assert!(pkce.verify(&original).is_ok());
    }

    #[test]
    fn test_verify_s256_pkce_fails() {
        let original = "xWbeysN3C5LiX63px9i0JJoAl90N7BBP14QUa8kLIeI28ETjFedv9QBl".to_string();
        let challenge = base64_url::encode(&Sha256::digest(original.clone()));
        let other_challenge = "cj6nGbXUF9CQlvllAgWQ0t2AaIjzrMXopw3PLqFkwB6yK70mVZk6v97K".to_string();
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
