use actix_web::{get, HttpRequest, Responder};
use actix_web::web::{Data, Json};
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::state::AppState;

#[utoipa::path(get,
    path = "profile_categories/",
    tag="User",
    context_path = "api/config/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get user's details", body = User)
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