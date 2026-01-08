pub(crate) mod auth;
pub mod token;
pub mod user_info;

use std::fs;
use actix_web::{post, HttpResponse, Responder, Result};
use actix_web::web::{Data, Json};
use actix_web_httpauth::extractors::basic::BasicAuth;
use crate::data_models::requsts::TokenInfoRequest;
use crate::errors::ApiError;
use crate::state::AppState;

pub async fn get_oidc_config() ->  HttpResponse {
    let file = fs::File::open("sso_settings/open_id_config.json")
        .expect("file should open read only");
    let json: serde_json::Value = serde_json::from_reader(file)
        .expect("file should be proper JSON");
    HttpResponse::Ok().json(json)
}

#[utoipa::path(
    post,
    path = "revoke/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    request_body=TokenInfoRequest,
    responses(
        (status = 200, description = "Revokes tokens")
    )
)]
#[post("/revoke")]
pub async fn revoke_token(payload: Json<TokenInfoRequest>, data: Data<AppState>) -> Result<HttpResponse, ApiError> {
    data.validate_client(&payload.client).await?;
    data.delete_token(payload.into_inner()).await?;
    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    post,
    path = "introspect/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    request_body=TokenInfoRequest,
    responses(
        (status = 200, description = "Revokes tokens")
    )
)]
#[post("/introspect")]
pub async fn introspect(payload: Json<TokenInfoRequest>, data: Data<AppState>) -> Result<impl Responder, ApiError> {
    data.validate_client(&payload.client).await?;
    let response = data.introspect_token(payload.into_inner()).await?;
    Ok(Json(response))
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