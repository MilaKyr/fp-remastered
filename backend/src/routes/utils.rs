use crate::errors::ApiError;
use crate::state::AppState;
use actix_identity::Identity;
use std::str::FromStr;
use uuid::Uuid;

pub async fn verify_user(user: &Option<Identity>, state: &AppState) -> Result<Uuid, ApiError> {
    let user = user.as_ref().ok_or(ApiError::Unauthorized)?;
    let identity = user.id().map_err(|_| ApiError::Unauthorized)?;
    let user_id = Uuid::from_str(&identity).map_err(|_| ApiError::Unauthorized)?;
    if state
        .use_exists(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)? {
        return Ok(user_id)
    }
    Err(ApiError::Unauthorized)
}

pub async fn verify_client(client: &Option<Identity>, state: &AppState) -> Result<Uuid, ApiError> {
    let client = client.as_ref().ok_or(ApiError::Unauthorized)?;
    let identity = client.id().map_err(|_| ApiError::Unauthorized)?;
    let client_id = Uuid::from_str(&identity).map_err(|_| ApiError::Unauthorized)?;
    state
        .client_exists(&client_id)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    Ok(client_id)
}

