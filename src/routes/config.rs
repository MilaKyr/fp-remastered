use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json};
use actix_web::{get, Responder};

#[utoipa::path(get,
    path = "profile_categories/",
    tag="Config",
    context_path = "api/config/",
    responses(
        (status = 200, description = "Get user's profile categories", body = Vec<String>)
    )
)]
#[get("/profile_categories")]
async fn profile_categories(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&user, &state).await?;
    let categories = state
        .get_categories_for(&user_id)
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(categories))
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
async fn available_scopes(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&user, &state).await?;
    let ids = state
        .get_claim_ids()
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(ids))
}
