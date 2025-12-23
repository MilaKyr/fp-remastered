pub mod sso;
pub use sso::*;

use actix_web::{post, HttpRequest, HttpResponse, Responder};
use actix_session::Session;
use actix_web::http::header::{CacheControl, CacheDirective, PRAGMA};
use actix_web::web::{Data, Json};
use actix_web_httpauth::extractors::basic::BasicAuth;
use serde::{Serialize, Deserialize};
use utoipa::ToSchema;
use crate::data_models::{AuthRequest, Consent, TokenRequest};
use crate::errors::ApiError;
use crate::routes::token::get_token;
use crate::state::AppState;


#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginCredentials {
    email: String,
    master_password_hash: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RegistrationCredentials {
    email: String,
    name: String,
    surname: String,
    master_password_hash: String,
    protected_symmetric_key: String
}

#[post("/echo")]
pub async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

#[utoipa::path(
    responses(
        (status = 200, description = "Login a usize")
    )
)]
#[post("/login")]
pub async fn login(payload: Json<LoginCredentials>, state: Data<AppState>, session: Session) -> impl Responder {
    match state.login_user(&payload.email, payload.master_password_hash.clone()).await {
        Ok((user_id, key)) => {
            session.insert("user", user_id).expect("Failed to create session");
            HttpResponse::Ok().json(key)
        },
        Err(err) => {
            eprintln!("{err}");
            HttpResponse::BadRequest().finish()
        }
    }
}
#[utoipa::path(
    responses(
        (status = 201, description = "Register a user")
    )
)]
#[post("/register")]
pub async fn register(payload: Json<RegistrationCredentials>,state: Data<AppState>, session: Session) -> impl Responder {
    match state.register(&payload.email, &payload.name, &payload.surname,
                                        payload.master_password_hash.clone(), payload.protected_symmetric_key.clone()).await {
        Ok(user_id) => {
            session.insert("user", user_id).expect("Failed to create session");
            HttpResponse::Ok().finish()
        },
        Err(err) => {
            eprintln!("{err}");
            HttpResponse::BadRequest().finish()
        }
    }
}

#[utoipa::path(
    responses(
        (status = 201, description = "Create a new consent")
    )
)]
#[post("/consent")]
pub async fn consent(payload: Json<Consent>, state: Data<AppState>, session: Session) -> actix_web::Result<impl Responder, ApiError> {
    let session_user = session.get::<String>(&"user").map_err(|_| ApiError::SessionExpired)?;
    if session_user.is_none() {
        return Err(ApiError::Unauthorized);
    }
    let checked_user = state.check_user(&session_user.unwrap()).await;
    if !checked_user.is_ok_and(|exists| exists == true) {
        return Err(ApiError::Unauthorized);
    }
    let consent_id = state.create_consent(&*payload).await.map_err(|err| Into::<ApiError>::into(err))?;
    let auth_code = state.get_auth_code(consent_id).await.map_err(|err| Into::<ApiError>::into(err))?;
    Ok(Json(auth_code))
}

#[utoipa::path(post, path="/api/sso/authorize",
    responses(
        (status = 201, description = "Create a new flight")
    )
)]
pub async fn post_authorize(req: HttpRequest, payload: Json<AuthRequest>, data: Data<AppState>) -> impl Responder {
    match inner_authorize_client(payload, data).await {
        Ok(scope) => HttpResponse::Ok().json(scope).respond_to(&req),
        Err(_) => HttpResponse::InternalServerError().finish()
    }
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

#[utoipa::path(post, path="/api/sso/token",
    responses(
        (status = 200, description = "Exchange auth code for token")
    )
)]
pub async fn token(payload: Json<TokenRequest>, data: Data<AppState>) -> HttpResponse {
    match get_token(payload, data).await {
        Ok(response) => HttpResponse::Ok()
            .append_header(CacheControl(vec![CacheDirective::NoStore]))
            .append_header((PRAGMA, "no_store"))
            .json(response),
        Err(err) => {
            println!("{err:?}");
            HttpResponse::InternalServerError().finish()
        }
    }
}




