pub(crate) mod auth;
pub mod token;
pub mod user_info;
mod utils;

use crate::data_models::requsts::AuthGetRequest;
use crate::data_models::TokenType;
use crate::errors::{ApiError, TokenError};
use crate::routes::sso::utils::{client, get_appropriate_response, redirect_to};
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Form, Json, Query};
use actix_web::{get, post, HttpRequest, HttpResponse, Responder, Result};
use actix_web_httpauth::extractors::basic::BasicAuth;
use std::collections::HashMap;
use std::{env, fs};
use actix_web::body::EitherBody;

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


#[post("/revoke")]
pub async fn revoke_token(
    payload: Form<HashMap<String, String>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<HttpResponse, TokenError> {
    let payload = payload.into_inner();
    let backend_url = env::var("BACKEND_URL").map_err(|_| TokenError::ServerError)?;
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

#[post("/introspect")]
pub async fn introspect(
    payload: Form<HashMap<String, String>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<impl Responder, TokenError> {
    let payload = payload.into_inner();
    let backend_url = env::var("BACKEND_URL").map_err(|_| TokenError::ServerError)?;
    let iss = env::var("ISS_NAME").map_err(|_| TokenError::ServerError)?;
    let client_id = client(&payload, &data, auth, &backend_url).await?;
    let token = payload.get("token").ok_or(TokenError::InvalidRequest)?;
    let token_type = match payload.get("token_type") {
        Some(val) => serde_json::from_str::<TokenType>(val).ok(),
        None => None,
    };
    let response = data
        .introspect_token(&client_id, token, &token_type, iss)
        .await
        .map_err(|_| TokenError::ServerError)?;
    Ok(Json(response))
}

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

#[get("/redirect")]
pub async fn redirect(
    request: HttpRequest,
    query: Query<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let iss = env::var("ISS_NAME").map_err(|_| ApiError::InternalError)?;
    let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
    let q = query.into_inner();
    if state
        .authorised_client(&q.client_id, &q.redirect_uri)
        .await?
    {
        if let Some(consent_id) = state.get_consent_if_exists(&user_id, &q.client_id).await {
            state.save_auth_request(&q).await?;
            let code = state.get_auth_code(consent_id).await?;
            let url_params = vec![("code", &*code), ("state", &*q.state), ("iss", &*iss)];
            return Ok(get_appropriate_response(
                &request,
                q.response_mode.and_then(|v| Some(v.to_string())),
                &q.redirect_uri,
                &url_params,
            ));
        }
    }
    Ok(redirect_to(&request, &format!("{frontend_url}/notFound")))
}

#[get("/redirect/cancel")]
pub async fn redirect_canceled(
    request: HttpRequest,
    query: Form<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let _ = verify_user(&user, &state).await?;
    let iss = env::var("ISS_NAME").map_err(|_| ApiError::InternalError)?;
    let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
    let q = query.into_inner();
    if state
        .authorised_client(&q.client_id, &q.redirect_uri)
        .await?
    {
        let url_params = vec![
            ("error", "access_denied"),
            ("state", &*q.state),
            ("iss", &*iss),
        ];
        return Ok(get_appropriate_response(
            &request,
            q.response_mode.and_then(|v| Some(v.to_string())),
            &q.redirect_uri,
            &url_params,
        ));
    }
    Ok(redirect_to(&request, &format!("{frontend_url}/notFound")))
}

#[get("/redirect/default")]
pub async fn redirect_to_rp(
    request: HttpRequest,
    query: Query<HashMap<String, String>>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let iss = env::var("ISS_NAME").map_err(|_| ApiError::InternalError)?;
    let q = AuthGetRequest::from(&query.into_inner());
    if state
        .authorised_client(&q.client_id, &q.redirect_uri)
        .await?
    {
        state.save_auth_request(&q).await?;
        if let Some(consent_id) = state.get_consent_if_exists(&user_id, &q.client_id).await {
            let code = state.get_auth_code(consent_id).await?;
            let url_params = vec![("code", &*code), ("state", &*q.state), ("iss", &*iss)];
            return Ok(get_appropriate_response(
                &request,
                q.response_mode.and_then(|p| Some(p.to_string())),
                &q.redirect_uri,
                &url_params,
            ));
        }
    }
    let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
    Ok(redirect_to(&request, &format!("{frontend_url}/notFound")))
}
