mod requsts;
mod token;
mod pkce;
mod consent;

use std::fmt::{Display, Formatter};
use base64::Engine;
use base64::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use token::*;
pub use consent::*;
pub use pkce::PKCE;
pub use requsts::{AuthRequest, Scope, ScopeName};

#[derive(Serialize, Deserialize, Debug, ToSchema, Clone)]
pub struct Client {
    id: Uuid,
    secret: String,
    pub redirect_uri: String,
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
