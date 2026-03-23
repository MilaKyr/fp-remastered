use crate::errors::ApiError;
use crate::routes::utils::{verify_client, verify_user};
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json};
use actix_web::{get, Error, Responder};

/**
User's profile categories
*/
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

/**
Available scopes and their IDs
*/
#[get("/scopes")]
async fn available_scopes(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder> {
    if let Err(ApiError::Unauthorized) = verify_user(&user, &state).await {
        if let Err(ApiError::Unauthorized) = verify_client(&user, &state).await {
            return Err(Error::from(ApiError::Unauthorized));
        }
    }
    let ids = state
        .get_claim_ids()
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(ids))
}
