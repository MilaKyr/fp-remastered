pub mod sso;
pub mod user;
mod utils;
pub mod profile;
pub mod access_history;
pub mod consent;
pub mod auth;
pub mod config;
pub mod shared_profile_claims;

pub use sso::*;
pub use user::*;
pub use profile::*;
pub use access_history::*;
pub use consent::*;
pub use auth::*;
pub use config::*;
pub use shared_profile_claims::*;


use actix_web::{get, post, HttpRequest, HttpResponse, Responder};
use actix_web::web::{Data, Json};
use serde::{Serialize, Deserialize};
use serde_json::json;
use utoipa::ToSchema;
use crate::data_models::FlatProfile;
use crate::errors::ApiError;
use crate::jwt::{decode_token, is_valid};
use crate::state::AppState;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginCredentials {
    pub email: String,
    pub master_password_hash: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegistrationCredentials {
    pub email: String,
    pub master_password_hash: String,
    pub protected_symmetric_key: String
}

#[post("/echo")]
pub async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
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
async fn dashboard(req: HttpRequest, state: Data<AppState>) -> actix_web::Result<impl Responder> {
    let token = req.cookie("token").ok_or(ApiError::Unauthorized)?;
    let user_token = decode_token(token.value()).map_err(|_| ApiError::Unauthorized)?;
    if is_valid(&user_token.claims) {
        let user = state.get_user(user_token.claims.user_id()).await.map_err(|_| ApiError::Unauthorized)?;
        let profiles = state.get_profiles_for(user_token.claims.user_id()).await.map_err(|_| ApiError::Unauthorized)?;
        let mut flat_profiles = vec![];
        for profile in profiles.into_iter() {
            if let Ok(flat_profile) = FlatProfile::try_from(profile) {
                flat_profiles.push(flat_profile);
            }
        }
        return Ok(Json(json!({"user": user, "profiles": flat_profiles})));
    }
    Err(ApiError::Unauthorized.into())
}







