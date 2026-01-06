use actix_web::{post, HttpResponse};
use actix_web::http::header::{CacheControl, CacheDirective, PRAGMA};
use actix_web::web::{Json, Data};
use crate::data_models::TokenRequest;
use crate::errors::ApiError;
use crate::state::AppState;


#[utoipa::path(
    post,
    path = "token/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    request_body=TokenRequest,
    responses(
        (status = 200, description = "Requested tokens", body=TokenResponse)
    )
)]
#[post("/token")]
pub async fn get_token(payload: Json<TokenRequest>, data: Data<AppState>) -> Result<HttpResponse, ApiError> {
    data.validate_client(&payload.client).await?;
    data.validate_redirect_uri_from_auth(&payload.client).await?;
    data.validate_pkce(&payload.client, &payload.code_verifier()).await?;
    let response = data.get_tokens(&payload.client, &payload.code()).await?;
    data.delete_after_token(&payload.client, payload.code().to_string()).await?;
    Ok(HttpResponse::Ok()
        .append_header(CacheControl(vec![CacheDirective::NoStore]))
        .append_header((PRAGMA, "no_store"))
        .json(response))
}