pub mod auth;
pub mod client;
pub mod config;
pub mod consent;
pub mod otp;
pub mod profile;
pub mod settings;
pub mod shared_profile_claims;
pub mod sso;
pub mod user;
mod utils;
pub mod business;

use actix_identity::Identity;
pub use auth::*;
pub use client::*;
pub use config::*;
pub use consent::*;
pub use otp::*;
pub use profile::*;
pub use settings::*;
pub use shared_profile_claims::*;
pub use sso::*;
pub use user::*;
pub use business::*;

use crate::data_models::FlatProfile;
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_web::web::{Data, Json};
use actix_web::{get, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginCredentials {
    pub email: String,
    pub master_password_hash: String,
    pub id_token: Option<String>
}


#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegistrationCredentials {
    pub email: String,
    pub master_password_hash: String,
    pub protected_symmetric_key: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ClientQuery {
    client_id: Uuid,
}
#[get("/health")]
pub async fn healthcheck() -> impl Responder {
    HttpResponse::Ok().finish()
}

#[utoipa::path(get,
    path = "dashboard/",
    tag="User",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Get user's details", body = User)
    )
)]
#[get("/dashboard")]
async fn dashboard(
    user: Option<Identity>,
    state: Data<AppState>,
) -> actix_web::Result<impl Responder> {
    let user_id = verify_user(&user, &state).await?;
    let user = state
        .get_user(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    let profiles = state
        .get_profiles_for(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    let mut flat_profiles = vec![];
    for profile in profiles.into_iter() {
        if let Ok(flat_profile) = FlatProfile::try_from(profile) {
            flat_profiles.push(flat_profile);
        }
    }
    Ok(Json(json!({"user": user, "profiles": flat_profiles})))
}
