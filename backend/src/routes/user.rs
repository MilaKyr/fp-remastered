use crate::data_models::user::PartialUserUpload;
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::routes::RegistrationCredentials;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::Json;
use actix_web::{delete, get, patch, put, web::Data, Responder};

/**
Return current user
*/
#[get("/")]
pub async fn who_am_i(
    user: Option<Identity>,
    state: Data<AppState>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let me = state
        .get_user(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    Ok(Json(me))
}

/**
Update user's credentials
*/
#[put("/auth")]
async fn update_credentials(
    state: Data<AppState>,
    payload: Json<RegistrationCredentials>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .update_credentials(&user_id, payload.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    if let Some(u) = user {
        u.logout();
    }
    Ok(())
}

/**
Update user's information
*/
#[patch("/")]
async fn partial_update_user(
    state: Data<AppState>,
    payload: Json<PartialUserUpload>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .update_user_partially(&user_id, payload.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(())
}

/**
Delete user
*/
#[delete("/")]
async fn delete_user(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .delete_user(&user_id)
        .await
        .map_err(|_| ApiError::InternalError)?;
    if let Some(user) = user {
        user.logout();
    }
    Ok(())
}
