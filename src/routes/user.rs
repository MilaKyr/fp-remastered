use actix_session::Session;
use actix_web::{delete, get, patch, put, web::{Data}, Responder};
use actix_web::web::Json;
use crate::data_models::User;
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;

#[get("/")]
async fn user_detail(state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&session, &state).await?;
    let user = state.get_user(user_id).await.map_err(|_| ApiError::Unauthorized)?;
    Ok(Json(user))
}

#[patch("/")]
async fn update_user(state: Data<AppState>, session: Session, payload: Json<User>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_user(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[put("/")]
async fn partial_update_user(state: Data<AppState>, session: Session, payload: Json<User>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_user(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}


#[delete("/")]
async fn delete_user(state: Data<AppState>, session: Session) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&session, &state).await?;
    state.delete_user(user_id).await.map_err(|_| ApiError::InternalError)?;
    Ok(())
}
