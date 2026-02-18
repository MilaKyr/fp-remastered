use crate::errors::ApiError;
use crate::state::AppState;
use actix_web::web::Json;
use actix_web::{web, Responder};
use actix_web_httpauth::extractors::bearer::BearerAuth;

#[utoipa::path(
    get,
    path = "userinfo/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    security(
        ("bearerAuth" = [])
    ),
    responses(
        (status = 200, description = "Requested user scopes", body=UserInfoResponse)
    )
)]
pub async fn user_info(
    access_token: BearerAuth,
    data: web::Data<AppState>,
) -> actix_web::Result<impl Responder, ApiError> {
    let response = data.get_user_info(access_token.token().to_string()).await?;
    Ok(Json(response))
}
