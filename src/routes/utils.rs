use std::str::FromStr;
use actix_session::Session;
use uuid::Uuid;
use crate::errors::ApiError;
use crate::state::AppState;

pub async fn verify_user(session: &Session, state: &AppState) -> Result<Uuid, ApiError>{
    let session_user = session.get::<String>(&"user").map_err(|_| ApiError::SessionExpired)?;
    if session_user.is_none() {
        return Err(ApiError::Unauthorized);
    }
    let user_id = session_user.unwrap();
    let user_uuid = Uuid::from_str(&user_id).map_err(|_| ApiError::Unauthorized)?;
    let checked_user = state.check_user(&user_uuid).await;
    if !checked_user.is_ok_and(|exists| exists == true) {
        return Err(ApiError::Unauthorized);
    }
    Ok(user_uuid)
}