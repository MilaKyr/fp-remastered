use crate::errors::ApiError;
use crate::state::AppState;
use actix_identity::Identity;
use std::str::FromStr;
use uuid::Uuid;

/**
Verifies user
*/
pub async fn verify_user(user: &Option<Identity>, state: &AppState) -> Result<Uuid, ApiError> {
    // check if Identity is not None
    let user = user.as_ref().ok_or(ApiError::Unauthorized)?;
    let identity = user.id().map_err(|_| ApiError::Unauthorized)?;
    // convert ID to UUID
    let user_id = Uuid::from_str(&identity).map_err(|_| ApiError::Unauthorized)?;
    // check if exists in the database
    if state
        .use_exists(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)? {
        return Ok(user_id)
    }
    Err(ApiError::Unauthorized)
}


/**
Verifies RP
*/
pub async fn verify_client(client: &Option<Identity>, state: &AppState) -> Result<Uuid, ApiError> {
    // check if Identity is not None
    let client = client.as_ref().ok_or(ApiError::Unauthorized)?;
    let identity = client.id().map_err(|_| ApiError::Unauthorized)?;
    // convert ID to UUID
    let client_id = Uuid::from_str(&identity).map_err(|_| ApiError::Unauthorized)?;
    // check if exists in the database
    state
        .client_exists(&client_id)
        .await
        .map_err(|_| ApiError::Unauthorized )?;
    Ok(client_id)
}

