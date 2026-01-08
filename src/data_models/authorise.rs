use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::data_models::RegisteredScope;

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct AuthResponse {
    scopes: Vec<RegisteredScope>,
    client_id: Uuid,
    client_key: String,
}

impl AuthResponse {
    pub fn new(client_id: Uuid, client_key: String, scopes: Vec<RegisteredScope>) -> Self {
        Self {scopes, client_id, client_key}
    }
}