use actix_session::Session;
use actix_web::{delete, get, patch, post, put, HttpResponse, Responder};
use actix_web::web::{Data, Json, Path};
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Consent, ExpireAfter};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "consent/",
    tag="Consent",
    context_path = "api/",
    request_body = Consent,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 201, description = "Auth code", body = String)
    )
)]
#[post("/")]
pub async fn create_consent(payload: Json<Consent>, state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&session, &state).await?;
    let consent_id = state.create_consent(&user_id, &*payload).await.map_err(|err| Into::<ApiError>::into(err))?;
    let auth_code = state.get_auth_code(consent_id).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(Json(auth_code))
}

#[utoipa::path(
    delete,
    path = "consent/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get consent", body = ConsentFull)
    )
)]
#[get("/{consent_id}")]
pub async fn get_consent(consent_id: Path<Uuid>, state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&session, &state).await?;
    let consent = state.get_consent(&user_id, &consent_id.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(Json(consent))
}

#[utoipa::path(
    delete,
    path = "consent/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Revoke consent")
    )
)]
#[delete("/{consent_id}")]
pub async fn revoke_consent(consent_id: Path<Uuid>, state: Data<AppState>, session: Session) -> actix_web::Result<HttpResponse, ApiError> {
    let user_id = verify_user(&session, &state).await?;
    state.revoke_consent(user_id, consent_id.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    patch,
    path = "consent/expiration/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Change consent expiration date")
    )
)]
#[patch("/expiration/{consent_id}")]
pub async fn change_expiration(consent_id: Path<Uuid>, payload: Json<ExpireAfter>, state: Data<AppState>, session: Session, ) -> actix_web::Result<HttpResponse, ApiError> {
    let user_id = verify_user(&session, &state).await?;
    state.change_expiration(user_id, consent_id.into_inner(), payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    patch,
    path = "consent/shared/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Partial edit details of shared profile")
    )
)]
#[patch("/shared/{consent_id}")]
pub async fn partial_edit_shared_claims(consent_id: Path<Uuid>, payload: Json<Vec<AcceptedScope>>, state: Data<AppState>, session: Session) -> actix_web::Result<HttpResponse, ApiError> {
    let user_id = verify_user(&session, &state).await?;
    state.edit_shared_claims(user_id, consent_id.into_inner(), payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    put,
    path = "consent/shared/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Edit details of shared profile")
    )
)]
#[put("/shared/{consent_id}")]
pub async fn edit_shared_claims(consent_id: Path<Uuid>, payload: Json<Vec<AcceptedScope>>, state: Data<AppState>, session: Session) -> actix_web::Result<HttpResponse, ApiError> {
    let user_id = verify_user(&session, &state).await?;
    state.edit_shared_claims(user_id, consent_id.into_inner(), payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(HttpResponse::Ok().finish())
}
