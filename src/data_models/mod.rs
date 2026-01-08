pub mod requsts;
pub mod token;
pub mod pkce;
pub mod consent;
pub mod user;
pub mod profile;
pub mod scope;
pub mod access_history;
pub mod relying_party;
pub mod user_info;
pub mod authorise;
pub mod key_type;
pub(crate) mod traits;
pub mod claim;

use std::fmt::{Display, Formatter};
use base64::Engine;
use base64::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use token::*;
pub use consent::*;
pub use pkce::PKCE;
pub use requsts::AuthRequest;
pub use access_history::*;
pub use claim::*;
pub use scope::{RegisteredScope, ScopeQueryResult};
pub use user::{User, LoggedUserModel};
pub use profile::*;
pub use relying_party::RelyingPartyUserBrief;
pub use user_info::*;
pub use authorise::*;
pub use key_type::KeyType;
pub use scope::*;

#[derive(Serialize, Deserialize, Debug, ToSchema, Clone, Default)]
pub struct Client {
    pub(crate) id: Uuid,
    pub(crate) secret: String,
    pub(crate) redirect_uri: String,
}

impl Client {
    pub fn id(&self) -> &Uuid {
        &self.id
    }
}


impl Display for Client {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let raw = format!("{}:{}", self.id.to_string(), self.secret);
        write!(f, "{}", BASE64_STANDARD.encode(raw.into_bytes()))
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
        let expected = BASE64_STANDARD.encode(format!("{}:{}", id, secret).into_bytes());
        assert_eq!(client.to_string(), expected);
    }
}
