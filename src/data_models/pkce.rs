use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, ToSchema)]
enum PKCEMethod {
    #[default]
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "s256")]
    S256
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct PKCE {
    challenge: String,
    method: PKCEMethod,
}


impl PKCE {
    pub fn verify(&self, code_verifier: &String) -> bool {
        match self.method {
            PKCEMethod::Plain => code_verifier == &self.challenge,
            PKCEMethod::S256 => {
                let hash = Sha256::digest(code_verifier);
                base64_url::encode(&hash) == self.challenge
            }
        }
    }
}