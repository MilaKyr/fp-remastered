use std::str::FromStr;
use actix_session::Session;
use uuid::Uuid;
use crate::errors::ApiError;
use crate::state::AppState;

pub async fn verify_user(session: &Session, state: &AppState) -> Result<Uuid, ApiError>{
    let session_user = session.get::<String>(&"user").map_err(|_| ApiError::SessionExpired)?;
    println!("session_user: {:?}", session_user);
    let user_id = session_user.ok_or(ApiError::Unauthorized)?;
    println!("user_id: {:?}", user_id);
    let user_uuid = Uuid::from_str(&user_id).map_err(|_| ApiError::Unauthorized)?;
    println!("user_uuid: {:?}", user_uuid);
    let checked_user = state.check_user(&user_uuid).await;
    if !checked_user.is_ok_and(|exists| exists) {
        return Err(ApiError::Unauthorized);
    }
    Ok(user_uuid)
}