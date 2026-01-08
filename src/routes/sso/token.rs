use actix_web::{post, HttpResponse};
use actix_web::http::header::{CacheControl, CacheDirective, PRAGMA};
use actix_web::web::{Json, Data};
use crate::data_models::{GrantType, TokenRequest};
use crate::errors::{ApiError, RequestError, StateError};
use crate::state::AppState;
use crate::data_models::traits::ScopeRequest;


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
    let token_req = payload.into_inner();
    data.validate_client(&token_req.client).await?;
    match token_req.grant_type {
        GrantType::AuthorizationCode => {
            data.validate_redirect_uri_from_auth(&token_req.client).await?;
            data.validate_pkce(&token_req.client, &token_req.code_verifier()).await?;
            let response = data.get_tokens(&token_req.client, &token_req.code(), &token_req.scope()).await?;
            data.delete_after_token(&token_req.client, token_req.code().to_string()).await?;
            Ok(HttpResponse::Ok()
                .append_header(CacheControl(vec![CacheDirective::NoStore]))
                .append_header((PRAGMA, "no_store"))
                .json(response))
        },
        GrantType::RefreshToken => {
            let token = token_req.refresh_token().map_err(|err| StateError::Request(RequestError::Sso(err)))?;
            let consent_id = data.validate_token(&token_req.client, token).await?;
            let response = data.renew_tokens(&token_req.client, consent_id, &token_req.scope()).await?;
            Ok(HttpResponse::Ok()
                .append_header(CacheControl(vec![CacheDirective::NoStore]))
                .append_header((PRAGMA, "no_store"))
                .json(response))
        }
    }
}