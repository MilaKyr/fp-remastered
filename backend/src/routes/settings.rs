use crate::data_models::{DataType, LoginSettings};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Path};
use actix_web::{get, patch, Responder};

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
#[patch("/settings/login")]
async fn set_login_history(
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
#[get("/auth/login")]
async fn get_login_history(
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

