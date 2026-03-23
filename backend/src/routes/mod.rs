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

use actix_web::{get, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

/**
Login credentials
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginCredentials {
    pub email: String,
    pub master_password_hash: String,
    pub id_token: Option<String>
}

/**
Registration credentials
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct RegistrationCredentials {
    pub email: String,
    pub master_password_hash: String,
    pub protected_symmetric_key: String,
}

/**
Healthcheck endpoint
*/
#[get("/health")]
pub async fn healthcheck() -> impl Responder {
    HttpResponse::Ok().finish()
}

