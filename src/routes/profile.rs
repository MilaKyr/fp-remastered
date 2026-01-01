use actix_session::Session;
use actix_web::{delete, get, patch, post, put, web::{Data}, Responder};
use actix_web::web::{Json, Path};
use uuid::Uuid;
use crate::data_models::{NewProfile, Profile};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;

#[get("/{profile_id}")]
async fn profile_detail(profile_id: Path<Uuid>, state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.get_profile(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[get("/")]
async fn profiles_for(state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&session, &state).await?;
    let user = state.get_profiles_for(user_id).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[post("/")]
async fn create_profile(state: Data<AppState>, session: Session, payload: Json<NewProfile>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.create_profile(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[patch("/{profile_id}")]
async fn update_profile(state: Data<AppState>, session: Session, payload: Json<Profile>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_profile(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[put("/{profile_id}")]
async fn partial_update_profile(state: Data<AppState>, session: Session, payload: Json<Profile>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_profile(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}


#[delete("/{profile_id}")]
async fn delete_profile(profile_id: Path<Uuid>, state: Data<AppState>, session: Session) -> actix_web::Result<(), ApiError> {
    let _ = verify_user(&session, &state).await?;
    state.delete_profile(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(())
}
