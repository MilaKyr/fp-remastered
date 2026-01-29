use actix_session::Session;
use actix_web::{delete, get, patch, post, HttpRequest, HttpResponse, Responder};
use actix_web::web::{Data, Json, Path};
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Consent, ExpireAfter};
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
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
    get,
    path = "consents",
    tag="Consent",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get consents", body = Vec<ConsentItem>)
    )
)]
#[get("/")]
pub async fn get_consents_for(state: Data<AppState>, req: HttpRequest,) -> actix_web::Result<impl Responder, ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let consent = state.get_consents_for(user_token.claims.user_id()).await.map_err(|err| Into::<ApiError>::into(err))?;
        return Ok(Json(consent))
    }
    Err(ApiError::Unauthorized.into())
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
pub async fn revoke_consent(consent_id: Path<Uuid>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.revoke_consent(user_token.claims.user_id(), consent_id.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
        return Ok(())
    }
    Err(ApiError::Unauthorized.into())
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
    state.update_shared_claims(&user_id, consent_id.into_inner(), payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    delete,
    path = "consents",
    tag="Consent",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Purge all consents")
    )
)]
#[delete("/")]
pub async fn delete_all_consents_for(state: Data<AppState>, req: HttpRequest,) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.delete_consents(user_token.claims.user_id()).await.map_err(|err| Into::<ApiError>::into(err))?;
        return Ok(())
    }
    Err(ApiError::Unauthorized.into())
}

