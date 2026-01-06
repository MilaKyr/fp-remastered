pub(crate) mod auth;
pub mod token;
pub mod user_info;

use std::fs;
use actix_web::{post, HttpResponse, Result};
use actix_web::web::{Data, Json};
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
pub async fn introspect(payload: Json<TokenInfoRequest>, data: Data<AppState>) -> Result<HttpResponse, ApiError> {
    data.validate_client(&payload.client).await?;
    data.introspect_token(payload.into_inner()).await?;
    Ok(HttpResponse::Ok().finish())
}