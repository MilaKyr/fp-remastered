use actix_web::{delete, get, post, put, web::{Data}, HttpRequest, Responder};
use actix_web::web::{Json, Path};
use uuid::Uuid;
use crate::data_models::{FlatProfile, UploadProfile};
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::state::AppState;

#[utoipa::path(
    get,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    params(("profile_id" = Uuid, Query,),
            ("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get profile details", body = FlatProfile)
    )
)]
#[get("/{profile_id}")]
async fn profile_detail(profile_id: Path<Uuid>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<impl Responder, ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let profile = state.get_profile(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
        let flat_profile = FlatProfile::try_from(profile)?;
        return Ok(Json(flat_profile));
    }
    Err(ApiError::Unauthorized.into())

}


#[utoipa::path(
    get,
    path = "profiles",
    tag="Profile",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get all profiles for the user", body = Vec<Profile>)
    )
)]
#[get("/")]
async fn profiles_for(state: Data<AppState>, req: HttpRequest) -> actix_web::Result<impl Responder> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let user = state.get_profiles_for(user_token.claims.user_id()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(Json(user))
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    post,
    path = "profile/",
    tag="Profile",
    context_path = "api/",
    request_body = UploadProfile,
    params(("user_id" = Uuid, Cookie, description = "User ID")),
    responses(
        (status = 204, description = "Create new profile"),
    )
)]
#[post("/")]
async fn create_profile(state: Data<AppState>, req: HttpRequest, payload: Json<UploadProfile>) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.create_profile(user_token.claims.user_id(), payload.into_inner())
            .await.map_err(|_| ApiError::InternalError)?;
        return Ok(())
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    put,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    request_body = UploadProfile,
    params(("user_id" = Uuid, Cookie, description = "User ID"), ("profile_id" = Uuid, Query, description = "Profile ID")),
    responses((status = 204, description = "Update profile"))
)]
#[put("/{profile_id}")]
async fn update_profile(profile_id: Path<Uuid>, state: Data<AppState>, req: HttpRequest, payload: Json<UploadProfile>) -> actix_web::Result<(), ApiError> {
    println!("{profile_id:?}, {payload:?}");
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.update_profile(profile_id.into_inner(), payload.into_inner()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    get,
    path = "profile/consents/{profile_id}",
    tag="Profile",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie, description = "User ID")),
    responses(
        (status = 200,
        description = "Gets array of consent and relevant RP's public key to encrypt the updated profile",
        body = Vec<SharedProfileUpdate>)
    )
)]
#[get("/consents/{profile_id}")]
async fn partial_update_profile(profile_id: Path<Uuid>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<impl Responder> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let info = state.get_consent_info(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(Json(info));
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    delete,
    path = "profile/{profile_id}",
    tag="Profile",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie, description = "User ID"),
            ("profile_id" = Uuid, Query, description = "Profile ID")),
    responses(
        (status = 204, description = "Delete profile")
    )
)]
#[delete("/{profile_id}")]
async fn delete_profile(profile_id: Path<Uuid>, state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.delete_profile(profile_id.into_inner()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}

#[utoipa::path(
    delete,
    path = "profiles",
    tag="Profile",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie, description = "User ID")),
    responses(
        (status = 204, description = "Delete all profile")
    )
)]
#[delete("/")]
async fn delete_profiles(state: Data<AppState>, req: HttpRequest) -> actix_web::Result<(), ApiError> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        state.delete_profiles(user_token.claims.user_id()).await.map_err(|_| ApiError::InternalError)?;
        return Ok(());
    }
    Err(ApiError::Unauthorized.into())
}
