pub mod access_history;
pub mod claim;
pub mod consent;
pub mod key_type;
mod otp;
pub mod pkce;
pub mod profile;
pub mod relying_party;
pub mod requsts;
pub mod scope;
pub mod settings;
pub mod token;
pub mod user;
pub mod user_info;
mod utils;
pub mod email;
pub mod business;
pub mod traits;
pub mod swagger;

use base64::prelude::*;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use utoipa::ToSchema;
use uuid::Uuid;

pub use traits::*;
pub use access_history::*;
pub use claim::*;
pub use consent::*;
pub use key_type::KeyType;
pub use otp::*;
pub use pkce::PKCE;
pub use profile::*;
pub use relying_party::RelyingPartyUserBrief;
pub use scope::*;
pub use scope::{RegisteredScope, ScopeQueryResult};
pub use settings::*;
pub use token::*;
pub use user::{User};
pub use user_info::*;
pub use email::*;
pub use utils::{is_valid_scope, transform_scopes};

/**
Relying party.
Contains ID, secret and redirect URI
*/
#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct Client {
    #[serde(alias = "client_id")]
    pub(crate) id: Uuid,
    #[serde(alias = "client_secret")]
    pub(crate) secret: String,
    pub(crate) redirect_uri: String,
}

impl Client {
    /// returns RP ID
    pub fn id(&self) -> &Uuid {
        &self.id
    }
}

/**
Display trait implementation for client
*/
impl Display for Client {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", BASE64_STANDARD.encode(self.id.into_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_id() {
        let id = Uuid::new_v4();
        let client = Client {
            id: id.clone(),
            ..Default::default()
        };
        assert_eq!(client.id().to_string(), id.to_string());
    }

    #[test]
    fn test_client_to_string() {
        let id = Uuid::new_v4();
        let secret = "some_secret".to_string();
        let client = Client {
            id: id.clone(),
            secret: secret.clone(),
            ..Default::default()
        };
        let expected = BASE64_STANDARD.encode(id.into_bytes());
        assert_eq!(client.to_string(), expected);
    }
}
