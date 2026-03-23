use crate::data_models::{UpdatedClaims};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Path};
use actix_web::{get, patch, Responder};
use uuid::Uuid;

/**
Update shared claims
*/
#[patch("/shared/{consent_id}")]
pub async fn update_shared_claims(
    consent_id: Path<Uuid>,
    payload: Json<UpdatedClaims>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .update_shared_claims(&user_id, &consent_id.into_inner(), payload.into_inner())
        .await
        .map_err(|err| Into::<ApiError>::into(err))?;
    Ok(Json("success"))
}

/**
Returns shared claims
*/
#[get("/shared/{consent_id}")]
pub async fn get_shared_claims(
    consent_id: Path<Uuid>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let shared_claims = state
        .get_shared_claims(&user_id, &consent_id.into_inner())
        .await
        .map_err(|err| Into::<ApiError>::into(err))?;
    Ok(Json(shared_claims))
}

