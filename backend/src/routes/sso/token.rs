use super::utils::{token_client};
use crate::data_models::{GrantType, ScopeType};
use crate::errors::{DatabaseError, StateError, TokenError};
use crate::state::AppState;
use actix_web::http::header::{CacheControl, CacheDirective, PRAGMA};
use actix_web::web::{Data, Json};
use actix_web::{post, HttpResponse};
use actix_web_httpauth::extractors::basic::BasicAuth;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::env;
use std::str::FromStr;

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthClaims {
    iss: String,
    sub: String,
    aud: String,
    jti: String,
    exp: usize,
}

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
pub async fn get_token(
    payload: Json<HashMap<String, String>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<HttpResponse, TokenError> {
    let iss = env::var("ISS_NAME").map_err(|_| TokenError::ServerError)?;
    let payload = payload.into_inner();
    let client = token_client(&payload, &data, auth, &iss).await?;
    let grant_type = payload
        .get("grant_type")
        .ok_or(TokenError::InvalidRequest)?;
    println!("{grant_type:?}");
    let response = match GrantType::from_str(grant_type)? {
        GrantType::AuthorizationCode => {
            data.validate_redirect_uri_from_auth(&client)
                .await
                .map_err(|err| match err {
                        StateError::DatabaseError(DatabaseError::NotFound(_)) => {
                            TokenError::InvalidRequest
                        }
                        _ => TokenError::ServerError,
                    }
                )?;
            println!("validate_redirect_uri_from_auth");
            let code_verifier = payload
                .get("code_verifier")
                .ok_or(TokenError::InvalidRequest)?;
            println!("code_verifier");
            data.validate_pkce(&client, code_verifier)
                .await
                .map_err(|_| TokenError::InvalidRequest)?;
            let code = payload.get("code").ok_or(TokenError::InvalidRequest)?;
            println!("code");
            let consent_id = data
                .validate_code(&client.id, code)
                .await
                .map_err(|_| TokenError::InvalidGrant)?;
            println!("consent_id");
            let response = data
                .get_tokens(&client, &consent_id)
                .await
                .map_err(|_| TokenError::ServerError)?;
            println!("response");
            data.delete_after_token(&client, code.to_string())
                .await
                .map_err(|_| TokenError::ServerError)?;
            println!("delete_after_token");
            let _ = data.save_access(&consent_id).await;
            println!("save_access");
            response
        }
        GrantType::RefreshToken => {
            let token = payload
                .get("refresh_token")
                .ok_or(TokenError::InvalidGrant)?;
            let consent_id = data.validate_token(&client, &token).await?;
            let consent_key = data
                .get_consent_key(&consent_id)
                .await
                .map_err(|_| TokenError::ServerError)?;
            let scopes = get_scope(&payload)?;
            let _ = data.save_access(&consent_id).await;
            data.renew_tokens(consent_id, &scopes, consent_key)
                .await
                .map_err(|_| TokenError::ServerError)?
        }
    };
    Ok(HttpResponse::Ok()
        .append_header(CacheControl(vec![CacheDirective::NoStore]))
        .append_header((PRAGMA, "no_store"))
        .json(response))
}
