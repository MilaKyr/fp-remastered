use crate::data_models::{AcceptedScope, RevokedClaims};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Path};
use actix_web::{patch, put};
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "consent/shared/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Update details of shared profile")
    )
)]
#[put("/shared/{consent_id}")]
pub async fn update_shared_claims(
    consent_id: Path<Uuid>,
    payload: Json<Vec<AcceptedScope>>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .update_shared_claims(&user_id, consent_id.into_inner(), payload.into_inner())
        .await
        .map_err(|err| Into::<ApiError>::into(err))?;
    Ok(())
}

#[utoipa::path(
    put,
    path = "consent/shared/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 204, description = "Delete claims from shared profile")
    )
)]
#[patch("/shared/{consent_id}")]
pub async fn delete_shared_claims(
    consent_id: Path<Uuid>,
    payload: Json<RevokedClaims>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .delete_shared_claims(&user_id, &consent_id.into_inner(), &payload.into_inner())
        .await
        .map_err(|err| Into::<ApiError>::into(err))?;
    Ok(())
}
