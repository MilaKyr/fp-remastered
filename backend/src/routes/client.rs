use crate::data_models::relying_party::RelyingPartyEncrypted;
use crate::data_models::{transform_scopes, ConsentScope};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Path};
use actix_web::{get, post, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/**
Scope to check for RP
*/
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct ScopeToCheck {
    pub scopes: Option<String>,
}

/**
Scope response after validation
*/
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct ScopeResponse {
    pub scopes: ConsentScope,
    pub rp: RelyingPartyEncrypted,
}

/**
Checks and filters scope according to the registered and requested
*/
#[post("/scopes/{client_id}")]
pub async fn check_client_scopes(
    client_id: Path<Uuid>,
    payload: Json<ScopeToCheck>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let _ = verify_user(&user, &state).await?;
    let scope = transform_scopes(&payload.scopes);
    let client_id = client_id.into_inner();
    let scopes = state
        .match_requested_with_registered(&client_id, scope)
        .await?;
    let rp = state.get_client(&client_id).await?;
    let response = ScopeResponse {
        scopes: ConsentScope::new_with_scope(&scopes),
        rp,
    };
    Ok(Json(response))
}


/**
Basic RP information
*/
#[get("/{client_id}")]
pub async fn get_client_basic(
    client_id: Path<Uuid>,
    state: Data<AppState>,
) -> actix_web::Result<impl Responder> {
    let client_id = client_id.into_inner();
    let rp = state
        .get_client_basic(&client_id)
        .await
        .map_err(|_| ApiError::BadClientData)?;
    Ok(Json(rp))
}


