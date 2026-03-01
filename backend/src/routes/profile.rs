use crate::data_models::{FlatProfile, UploadProfile};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Json, Path};
use actix_web::{delete, get, post, put, web::Data, Responder};
use uuid::Uuid;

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
async fn profile_detail(
    profile_id: Path<Uuid>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let profile = state
        .get_profile(&user_id, profile_id.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    let flat_profile = FlatProfile::try_from(profile)?;
    Ok(Json(flat_profile))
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
async fn profiles_for(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&user, &state).await?;
    let profiles = state
        .get_profiles_for(&user_id)
        .await
        .map_err(|_| ApiError::InternalError)?;
    let mut flat_profiles = vec![];
    for profile in profiles.into_iter() {
        if let Ok(flat_profile) = FlatProfile::try_from(profile) {
            flat_profiles.push(flat_profile);
        }
    }
    Ok(Json(flat_profiles))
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
async fn create_profile(
    state: Data<AppState>,
    payload: Json<UploadProfile>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let id = state
        .create_profile(&user_id, payload.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json(id))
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
async fn update_profile(
    profile_id: Path<Uuid>,
    state: Data<AppState>,
    payload: Json<UploadProfile>,
    user: Option<Identity>,
) -> actix_web::Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .update_profile(&user_id, profile_id.into_inner(), payload.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json("success"))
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
async fn delete_profile(
    profile_id: Path<Uuid>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .delete_profile(&user_id, profile_id.into_inner())
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(())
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
async fn delete_profiles(
    state: Data<AppState>,
    user: Option<Identity>,
) -> actix_web::Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .delete_profiles(&user_id)
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(())
}
