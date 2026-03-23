pub mod auth;
pub mod token;
pub mod user_info;
mod utils;
mod client_auth;

use crate::sso::client_auth::client;
use crate::data_models::requsts::AuthGetRequest;
use crate::data_models::TokenType;
use crate::errors::{ApiError, TokenError};
use crate::routes::sso::utils::{get_appropriate_response, redirect_to};
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Form, Json, Query};
use actix_web::{get, post, HttpRequest, HttpResponse, Responder, Result};
use actix_web_httpauth::extractors::basic::BasicAuth;
use std::collections::HashMap;
use std::{fs};
use actix_web::body::EitherBody;

/**
OIDC metadata
*/
#[utoipa::path(
    description="Gets OIDC protocol specifications",
    summary="OIDC metadata",
    tag="Configuration",
    context_path = "/.well-known",
    responses(
        (status = 200, description = "Open ID Connect configurations", content_type="application/json")
    )
)]
#[get("/openid-configuration")]
pub async fn get_oidc_config() -> HttpResponse {
    let file =
        fs::File::open("sso_settings/open_id_config.json").expect("file should open read only");
    let json: serde_json::Value =
        serde_json::from_reader(file).expect("file should be proper JSON");
    HttpResponse::Ok().json(json)
}

/**
OAuth 2.0 metadata
*/
#[utoipa::path(
    description="Gets OAuth 2.0 protocol specifications",
    summary="OAuth 2.0 metadata",
    tag="Configuration",
    context_path = "/.well-known",
    responses(
        (status = 200, description = "OAuth 2.0 configurations", content_type="application/json")
    )
)]
#[get("/oauth-authorization-server")]
pub async fn get_oauth_config() -> HttpResponse {
    let file = fs::File::open("sso_settings/oauth_config_metadata.json")
        .expect("file should open read only");
    let json: serde_json::Value =
        serde_json::from_reader(file).expect("file should be proper JSON");
    HttpResponse::Ok().json(json)
}


/**
Token revocation
*/
#[post("/revoke")]
pub async fn revoke_token(
    payload: Form<HashMap<String, String>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<HttpResponse, TokenError> {
    let payload = payload.into_inner();
    let backend_url = data.config.sso.backend_url.clone();
    let client_id = client(&payload, &data, auth, &backend_url).await?;
    let token = payload.get("token").ok_or(TokenError::InvalidRequest)?;
    if let Some(val) = payload.get("token_token") {
        let token_type: TokenType =
            serde_json::from_str(val).map_err(|_| TokenError::UnsupportedTokenType)?;
        if token_type == TokenType::ID {
            return Err(TokenError::UnsupportedTokenType);
        }
    }
    data.delete_token(&client_id, token)
        .await
        .map_err(|_| TokenError::ServerError)?;
    Ok(HttpResponse::Ok().finish())
}

/**
Token introspect
*/
#[post("/introspect")]
pub async fn introspect(
    payload: Form<HashMap<String, String>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<impl Responder, TokenError> {
    let payload = payload.into_inner();
    let client_id = client(&payload, &data, auth, &data.config.sso.backend_url).await?;
    let token = payload.get("token").ok_or(TokenError::InvalidRequest)?;
    let token_type = payload.get("token_type")
        .and_then(|val| serde_json::from_str::<TokenType>(val).ok());
    let response = data
        .introspect_token(&client_id, token, &token_type, data.config.sso.iss.clone())
        .await
        .map_err(|_| TokenError::ServerError)?;
    Ok(Json(response))
}

/**
JWKS data
*/
#[utoipa::path(get, path="/.well-known/jwks",
    description="Gets JSON Web Token Keys for verifying the signature in ID token",
    summary="JWKS for signed ID token",
    tag="Configuration",
    responses(
        (status = 200, description = "JSON Web Token Keys", content_type="application/json")
    )
)]
#[get("/jwks")]
pub async fn jwks(data: Data<AppState>) -> Result<impl Responder, ApiError> {
    let jwks = data.get_jwks().await?;
    Ok(Json(jwks))
}

/**
Endpoint to use on the frontend to redirect user to the destination
*/
#[get("/redirect")]
pub async fn redirect(
    request: HttpRequest,
    query: Query<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let q = query.into_inner();
    if state
        .authorised_client(&q.client_id, &q.redirect_uri)
        .await?
    {
        if let Some(consent_id) = state.get_consent_if_exists(&user_id, &q.client_id).await {
            state.save_auth_request(&q).await?;
            let code = state.get_auth_code(consent_id).await?;
            let url_params = vec![("code", &*code), ("state", &*q.state), ("iss", &*state.config.sso.iss)];
            return Ok(get_appropriate_response(
                &request,
                q.response_mode.and_then(|v| Some(v.to_string())),
                &q.redirect_uri,
                &url_params,
            ));
        }
    }
    Ok(redirect_to(&request, &format!("{}/notFound", state.config.sso.frontend_url)))
}

/**
Redirection when user did not agree to share data.
redirect to RP's URL with error - access_denied
*/
#[get("/redirect/cancel")]
pub async fn redirect_canceled(
    request: HttpRequest,
    query: Form<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let _ = verify_user(&user, &state).await?;
    let q = query.into_inner();
    if state
        .authorised_client(&q.client_id, &q.redirect_uri)
        .await?
    {
        let url_params = vec![
            ("error", "access_denied"),
            ("state", &*q.state),
            ("iss", &*state.config.sso.iss),
        ];
        return Ok(get_appropriate_response(
            &request,
            q.response_mode.and_then(|v| Some(v.to_string())),
            &q.redirect_uri,
            &url_params,
        ));
    }
    Ok(redirect_to(&request, &format!("{}/notFound", state.config.sso.frontend_url)))
}

/**
Redirection to RP URL when only the prompt mandates to re-authenticate the user.
Otherwise, the user is already known to have consent with RP
*/
#[get("/redirect/default")]
pub async fn redirect_to_rp(
    request: HttpRequest,
    query: Query<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let q = query.into_inner();
    if state
        .authorised_client(&q.client_id, &q.redirect_uri)
        .await?
    {
        state.save_auth_request(&q).await?;
        if let Some(consent_id) = state.get_consent_if_exists(&user_id, &q.client_id).await {
            let code = state.get_auth_code(consent_id).await?;
            let url_params = vec![("code", &*code), ("state", &*q.state), ("iss", &*state.config.sso.iss)];
            return Ok(get_appropriate_response(
                &request,
                q.response_mode.and_then(|p| Some(p.to_string())),
                &q.redirect_uri,
                &url_params,
            ));
        }
    }
    Ok(redirect_to(&request, &format!("{}/notFound", state.config.sso.frontend_url)))
}
