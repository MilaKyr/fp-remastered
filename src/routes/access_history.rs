use actix_session::Session;
use actix_web::{get, web::{Data}, Responder};
use actix_web::web::{Json, Path};
use uuid::Uuid;
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "access/",
    tag="Access history",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get access history for all consents", body = Vec<AccessHistoryBrief>)
    )
)]
#[get("/")]
async fn access_history_for_user(state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&session, &state).await?;
    let access_history = state.get_access_history_for_user(user_id).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(access_history))
}

#[utoipa::path(
    get,
    path = "access/{consent_id}",
    tag="Access history",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get access history for specific consent", body = AccessHistory)
    )
)]
#[get("/{consent_id}")]
async fn access_history_for_profile(consent_id: Path<Uuid>, state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let access_history = state.get_access_history_for_consent(consent_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(access_history))
}

