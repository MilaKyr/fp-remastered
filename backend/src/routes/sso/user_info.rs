use crate::errors::ApiError;
use crate::state::AppState;
use actix_web::web::Json;
use actix_web::{get, web, Responder};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use crate::data_models::UserInfoResponse;

/**
Returns user info if access token is valid
*/
#[utoipa::path(
    description="Returns information about the user they consented to shared, associated with the provided Access token",
    summary="Userinfo endpoint",
    tag="Single-Sign On",
    context_path = "/oauth",
    security(
        ("api_key" = ["bearer"])
    ),
    params(
        ("Authorization", Header, description = "Bearer Access token from /token endpoint")
    ),
    responses(
        (status = 200, description = "Requested user scopes", body=UserInfoResponse),
        (status = 401, description = "Unauthorized Error")
    )
)]
#[get("/userinfo")]
pub async fn user_info(
    access_token: BearerAuth,
    data: web::Data<AppState>,
) -> actix_web::Result<impl Responder, ApiError> {
    let response = data.get_user_info(access_token.token().to_string()).await?;
    Ok(Json(response))
}
