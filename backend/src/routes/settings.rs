use crate::data_models::{DataType, LoginSettings, SessionSettings};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Path};
use actix_web::{get, patch, Responder};

#[utoipa::path(
    patch,
    path = "/session",
    tag="Settings",
    context_path = "api/user/settings",
    request_body = SessionSettings,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Update session duration")
    )
)]
#[patch("/session")]
async fn set_session(
    state: Data<AppState>,
    payload: Json<SessionSettings>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .update_session(&user_id, payload.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(())
}

#[utoipa::path(
    get,
    path = "/session",
    tag="Settings",
    context_path = "api/user/settings",
    request_body = SessionSettings,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get session duration")
    )
)]
#[get("/session")]
async fn get_session(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let duration = state
        .get_session(&user_id)
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(duration))
}

#[utoipa::path(
    patch,
    path = "/login",
    tag="Settings",
    context_path = "api/user/settings",
    request_body = LoginSettings,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get session duration")
    )
)]
#[patch("/login")]
async fn set_login(
    state: Data<AppState>,
    payload: Json<LoginSettings>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let duration = state
        .set_login(&user_id, payload.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(duration))
}

#[utoipa::path(
    get,
    path = "/login",
    tag="Settings",
    context_path = "api/user/settings",
    request_body = SessionSettings,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get session duration")
    )
)]
#[get("/login")]
async fn get_login(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let history = state
        .get_login_history(&user_id)
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(history))
}



#[utoipa::path(
    get,
    path = "/login",
    tag="Settings",
    context_path = "api/user/settings",
    request_body = SessionSettings,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get session duration")
    )
)]
#[get("/gdpr/{data_type}")]
async fn data_request(
    state: Data<AppState>,
    user: Option<Identity>,
    data_type: Path<DataType>
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let data = state
        .get_requested_data(&user_id, data_type.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(data))
}

