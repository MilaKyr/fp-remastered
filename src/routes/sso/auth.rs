use actix_web::web::{Json, Data};
use crate::state::AppState;
use crate::data_models::{AuthRequest, Scope};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::errors::{StateError};

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct AuthResponse {
    scopes: Vec<Scope>,
    client_id: Uuid,
    client_key: String,
}

impl AuthResponse {
    pub fn new(client_id: Uuid, client_key: String, scopes: Vec<Scope>) -> Self {
        Self {scopes, client_id, client_key}
    }
}

pub async fn inner_authorize_client(payload: Json<AuthRequest>, data: Data<AppState>) -> Result<AuthResponse, StateError> {
    data.validate_client(&payload.client).await?;
    data.save_auth_request(&payload.client, payload.pkce(), payload.nonce.clone(), payload.is_openid()).await?;
    let scopes = data.get_scope(&payload.client, payload.scope()).await?;
    let rp_public_key = data.get_client_key(&payload.client).await?;
    Ok( AuthResponse::new(payload.client.id().clone(), rp_public_key, scopes) )
}



