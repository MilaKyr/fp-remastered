use actix_web::{delete, post, put, HttpRequest};
use actix_web::web::{Data, Json, Path};
use uuid::Uuid;
use crate::data_models::AcceptedScope;
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::state::AppState;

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
pub async fn update_shared_claims(consent_id: Path<Uuid>, payload: Json<Vec<AcceptedScope>>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.update_shared_claims(user_token.claims.user_id(), consent_id.into_inner(), payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    delete,
    path = "consent/shared/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 204, description = "Delete claims from shared profile")
    )
)]
#[delete("/shared/{consent_id}")]
pub async fn delete_shared_claims(consent_id: Path<Uuid>, payload: Json<Vec<i32>>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.delete_shared_claims(user_token.claims.user_id(), &consent_id.into_inner(), &payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    post,
    path = "consent/shared/{consent_id}",
    tag="Consent",
    context_path = "api/",
    params(("consent_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 204, description = "Add new claims to shared profile")
    )
)]
#[post("/shared/{consent_id}")]
pub async fn insert_shared_claims(consent_id: Path<Uuid>, payload: Json<Vec<AcceptedScope>>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.add_shared_claims(user_token.claims.user_id(), &consent_id.into_inner(), payload.into_inner()).await.map_err(|err| Into::<ApiError>::into(err))?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}