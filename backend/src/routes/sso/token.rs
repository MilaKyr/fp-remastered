use crate::sso::client_auth::client;
use crate::sso::client_auth::token_client;
use super::utils::{duplicated_params};
use crate::data_models::{GrantType, ScopeType, TokenRequest, TokenResponse};
use crate::errors::{DatabaseError, StateError, TokenError};
use crate::state::AppState;
use actix_web::http::header::{CacheControl, CacheDirective, PRAGMA};
use actix_web::web::{Data, Form};
use actix_web::{post, HttpResponse};
use actix_web_httpauth::extractors::basic::BasicAuth;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

/**
Get scope for refresh token if present
*/
fn get_scope(payload: &HashMap<String, String>) -> Result<HashSet<ScopeType>, TokenError> {
    let mut result = HashSet::new();
    if let Some(scope) = payload.get("scope") {
        for sc in scope.split_ascii_whitespace() {
            match ScopeType::from_str(sc) {
                Ok(scope_type) => {
                    result.insert(scope_type);
                }
                Err(_) => return Err(TokenError::InvalidScope),
            }
        }
    }
    Ok(result)
}

/**
Token endpoint.
Implements two flows:
1. Exchange authorisation code for token
2. Refresh tokens with refresh token
*/
#[utoipa::path(
    description="Token endpoint to exchange authorisation code for access, refresh, and (if requested) ID token",
    summary="Token endpoint",
    tag="Single-Sign On",
    context_path = "/oauth",
    request_body(content=TokenRequest, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 200, description = "Requested tokens", body=TokenResponse)
    )
)]
#[post("/token")]
pub async fn get_token(
    payload: Form<Vec<(String, String)>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<HttpResponse, TokenError> {
    let payload = payload.into_inner();
    // check for duplicated parameters
    if duplicated_params(&payload) {
        return Err(TokenError::InvalidRequest);
    }
    let queries: HashMap<String, String> = payload.into_iter().collect();
    let backend_url = data.config.sso.backend_url.clone();
    // checks Grant type
    let grant_type = queries
        .get("grant_type")
        .ok_or(TokenError::InvalidRequest)?;
    let response = match GrantType::from_str(grant_type)? {
        GrantType::AuthorizationCode => {
            // exchanges authorisation code for tokens
            let client = token_client(&queries, &data, auth, &backend_url).await?;
            data.validate_redirect_uri_from_auth(&client)
                .await
                .map_err(|err| match err {
                    StateError::DatabaseError(DatabaseError::NotFound(_)) => {
                        TokenError::InvalidRequest
                    }
                    _ => TokenError::ServerError,
                }
                )?;
            let code_verifier = queries
                .get("code_verifier")
                .ok_or(TokenError::InvalidRequest)?;
            data.validate_pkce(&client, code_verifier)
                .await
                .map_err(|_| TokenError::InvalidRequest)?;
            let code = queries.get("code").ok_or(TokenError::InvalidRequest)?;
            let consent_id = data
                .validate_code(&client.id, code)
                .await
                .map_err(|_| TokenError::InvalidGrant)?;
            let response = data
                .get_tokens(&client, &consent_id)
                .await
                .map_err(|_| TokenError::ServerError)?;
            data.delete_after_token(&consent_id, &client, code.to_string())
                .await
                .map_err(|_| TokenError::ServerError)?;
            let _ = data.save_access(&consent_id).await;
            response
        }
        GrantType::RefreshToken => {
            // refreshes tokens
            let client_id = client(&queries, &data, auth, &backend_url).await?;
            let token = queries
                .get("refresh_token")
                .ok_or(TokenError::InvalidGrant)?;
            let consent_id = data.validate_token(&client_id, &token).await?;
            let consent_key = data
                .get_consent_key(&consent_id)
                .await
                .map_err(|_| TokenError::ServerError)?;
            let scopes = get_scope(&queries)?;
            let response = data.renew_tokens(consent_id, &scopes, consent_key)
                .await
                .map_err(|_| TokenError::ServerError)?;
            let _ = data.save_access(&consent_id).await;
            response
        }
    };
    Ok(HttpResponse::Ok()
        .append_header(CacheControl(vec![CacheDirective::NoStore]))
        .append_header((PRAGMA, "no_store"))
        .json(response))
}
