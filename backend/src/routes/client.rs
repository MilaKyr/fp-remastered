use crate::data_models::relying_party::RelyingPartyEncrypted;
use crate::data_models::{transform_scopes, ConsentScope};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Path};
use actix_web::{get, post, Responder};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub struct ScopeToCheck {
    pub scopes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub struct ScopeResponse {
    pub scopes: ConsentScope,
    pub rp: RelyingPartyEncrypted,
}

#[utoipa::path(
    post,
    path = "client/{client_id}",
    tag="Client",
    context_path = "api/",
    params(("client_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get client info", body = ScopeResponse)
    )
)]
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

#[utoipa::path(
    get,
    path = "client/{client_id}",
    tag="Client",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,)),
    responses(
        (status = 200, description = "Basic client information", body = RelyingPartyUserBrief)
    )
)]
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


