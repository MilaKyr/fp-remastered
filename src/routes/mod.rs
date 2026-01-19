pub mod sso;
pub mod user;
mod utils;
pub mod profile;
pub mod access_history;
pub mod consent;
pub mod auth;
pub mod config;

pub use sso::*;
pub use user::*;
pub use profile::*;
pub use access_history::*;
pub use consent::*;
pub use auth::*;
pub use config::*;


use actix_web::{post, HttpResponse, Responder};
use serde::{Serialize, Deserialize};
use utoipa::ToSchema;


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







