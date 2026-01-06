pub mod sso;
pub mod user;
mod utils;
pub mod profile;
pub mod access_history;
pub mod consent;
pub mod auth;

pub use sso::*;
pub use user::*;
pub use profile::*;
pub use access_history::*;
pub use consent::*;
pub use auth::*;


use actix_web::{post, HttpResponse, Responder};
use actix_web::web::Data;
use actix_web_httpauth::extractors::basic::BasicAuth;
use serde::{Serialize, Deserialize};
use utoipa::ToSchema;
use crate::state::AppState;


#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginCredentials {
    email: String,
    master_password_hash: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegistrationCredentials {
    pub email: String,
    pub name: String,
    pub surname: String,
    pub master_password_hash: String,
    pub protected_symmetric_key: String
}

#[post("/echo")]
pub async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}


#[utoipa::path(get, path="/api/.well-known/jwks",
    responses(
        (status = 200, description = "JSON Web Token Keys")
    )
)]
pub async fn jwks(_auth: BasicAuth, data: Data<AppState>) -> impl Responder {
    match data.get_jwks().await {
        Ok(jwks) => HttpResponse::Ok().json(jwks),
        Err(e) => {println!("{e}"); HttpResponse::InternalServerError().finish()}
    }
}




