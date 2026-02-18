use crate::data_models::user::PartialUserUpload;
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::routes::RegistrationCredentials;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::Json;
use actix_web::{delete, get, patch, put, web::Data, Responder};

#[utoipa::path(get,
    path = "user/",
    tag="User",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get user's details", body = User)
    )
)]
#[get("/")]
async fn user_detail(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&user, &state).await?;
    let user = state
        .get_user(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    Ok(Json(user))
}

#[utoipa::path(
    put,
    path = "user/",
    tag="User",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    request_body = User,
    responses(
        (status = 200, description = "Update user's details", body = User)
    )
)]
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

#[utoipa::path(
    patch,
    path = "user/",
    tag="User",
    context_path = "api/",
    request_body = PartialUserUpload,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Update partial user's details", body = User)
    )
)]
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

#[utoipa::path(
    delete,
    path = "user/",
    tag="User",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Delete user")
    )
)]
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
