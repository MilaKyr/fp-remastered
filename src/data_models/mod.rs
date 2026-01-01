mod requsts;
mod token;
mod pkce;
mod consent;
mod user;
mod profile;
mod scope;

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
pub use scope::{Scope, ScopeName};
pub use user::User;
pub use profile::{ProfileDetail, Profile, ProfileCategory, NewProfile};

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
