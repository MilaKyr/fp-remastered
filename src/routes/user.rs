
use actix_session::Session;
use actix_web::{delete, get, patch, put, web::{Data}, HttpRequest, Responder};
use actix_web::web::Json;
use crate::data_models::User;
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::routes::utils::verify_user;
use crate::state::AppState;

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
async fn user_detail(req: HttpRequest, state: Data<AppState>) -> actix_web::Result<impl Responder> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let user = state.get_user(user_token.claims.user_id()).await.map_err(|_| ApiError::Unauthorized)?;
        return Ok(Json(user));
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    patch,
    path = "user/",
    tag="User",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    request_body = User,
    responses(
        (status = 200, description = "Update user's details", body = User)
    )
)]
#[patch("/")]
async fn update_user(state: Data<AppState>, session: Session, payload: Json<User>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_user(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[utoipa::path(
    put,
    path = "user/",
    tag="User",
    context_path = "api/",
    request_body = User,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Update partial user's details", body = User)
    )
)]
#[put("/")]
async fn partial_update_user(state: Data<AppState>, session: Session, payload: Json<User>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_user(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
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
async fn delete_user(state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.delete_user(user_token.claims.user_id()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}
