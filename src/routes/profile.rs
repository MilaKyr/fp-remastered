use actix_session::Session;
use actix_web::{delete, get, patch, post, put, web::{Data}, HttpRequest, Responder};
use actix_web::web::{Json, Path};
use uuid::Uuid;
use crate::data_models::{NewProfile, Profile};
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::routes::utils::verify_user;
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    params(("profile_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get profile details", body = Profile)
    )
)]
#[get("/{profile_id}")]
async fn profile_detail(profile_id: Path<Uuid>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<impl Responder, ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let user = state.get_profile(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(Json(user));
    }
    Err(ApiError::Unauthorized.into())

}


#[utoipa::path(
    get,
    path = "profile/",
    tag="Profile",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get all profiles for the user", body = Vec<Profile>)
    )
)]
#[get("/")]
async fn profiles_for(state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&session, &state).await?;
    let user = state.get_profiles_for(user_id).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[utoipa::path(
    post,
    path = "profile/",
    tag="Profile",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 201, description = "Create profile", body = Profile)
    )
)]
#[post("/")]
async fn create_profile(state: Data<AppState>, session: Session, payload: Json<NewProfile>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.create_profile(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[utoipa::path(
    patch,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    request_body = Profile,
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Partially updates profile", body = Profile)
    )
)]
#[patch("/{profile_id}")]
async fn update_profile(state: Data<AppState>, session: Session, payload: Json<Profile>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_profile(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[utoipa::path(
    put,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    request_body = Profile,
    params(("user_id" = Uuid, Cookie, description = "User ID")),
    responses(
        (status = 200, description = "Updated profile", body = Profile)
    )
)]
#[put("/{profile_id}")]
async fn partial_update_profile(state: Data<AppState>, session: Session, payload: Json<Profile>) -> actix_web::Result<impl Responder> {
    let _ = verify_user(&session, &state).await?;
    let user = state.update_profile(payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(Json(user))
}

#[utoipa::path(
    delete,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    request_body = inline(Profile),
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Deletes profile")
    )
)]
#[delete("/{profile_id}")]
async fn delete_profile(profile_id: Path<Uuid>, state: Data<AppState>, session: Session) -> actix_web::Result<(), ApiError> {
    let _ = verify_user(&session, &state).await?;
    state.delete_profile(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
    Ok(())
}
