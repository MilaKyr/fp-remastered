use actix_web::{get, HttpRequest, Responder};
use actix_web::web::{Data, Json};
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::state::AppState;

#[utoipa::path(get,
    path = "profile_categories/",
    tag="Config",
    context_path = "api/config/",
    responses(
        (status = 200, description = "Get user's profile categories", body = Vec<String>)
    )
)]
#[get("/profile_categories")]
async fn profile_categories(req: HttpRequest, state: Data<AppState>) -> actix_web::Result<impl Responder> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let categories = state.get_categories_for(user_token.claims.user_id()).await
            .map_err(|_| ApiError::InternalError)?;
        return Ok(Json(categories))
    }
    Err(ApiError::Unauthorized.into())
}


#[utoipa::path(get,
    path = "scopes/",
    tag="Config",
    context_path = "api/config/",
    responses(
        (status = 200, description = "Get available scopes", body = Vec<ProfileScopeIds>)
    )
)]
#[get("/scopes")]
async fn available_scopes(req: HttpRequest, state: Data<AppState>) -> actix_web::Result<impl Responder> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let ids = state.get_claim_ids().await.map_err(|_| ApiError::InternalError)?;
        return Ok(Json(ids))
    }
    Err(ApiError::Unauthorized.into())
}

