pub(crate) mod auth;
pub mod token;
pub mod user_info;
mod utils;

use crate::data_models::requsts::AuthGetRequest;
use crate::data_models::TokenType;
use crate::errors::{ApiError, TokenError};
use crate::routes::sso::utils::{
    client, get_appropriate_response, get_appropriate_response_frontend, FrontendRedirect,
};
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json, Query, Redirect};
use actix_web::{get, post, HttpRequest, HttpResponse, Responder, Result};
use actix_web_httpauth::extractors::basic::BasicAuth;
use std::borrow::Cow;
use std::collections::HashMap;
use std::{env, fs};
use actix_web::body::EitherBody;
use actix_web::http::header;

#[get("/openid-configuration")]
pub async fn get_oidc_config() -> HttpResponse {
    let file =
        fs::File::open("sso_settings/open_id_config.json").expect("file should open read only");
    let json: serde_json::Value =
        serde_json::from_reader(file).expect("file should be proper JSON");
    HttpResponse::Ok().json(json)
}

#[get("/oauth-authorization-server")]
pub async fn get_oauth_config() -> HttpResponse {
    let file = fs::File::open("sso_settings/oauth_config_metadata.json")
        .expect("file should open read only");
    let json: serde_json::Value =
        serde_json::from_reader(file).expect("file should be proper JSON");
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
pub async fn revoke_token(
    payload: Json<HashMap<String, String>>,
    data: Data<AppState>,
    auth: Option<BasicAuth>,
) -> Result<HttpResponse, TokenError> {
    let payload = payload.into_inner();
    let iss = env::var("ISS_NAME").map_err(|_| TokenError::ServerError)?;
    let client_id = client(&payload, &data, auth, &iss).await?;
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
pub async fn introspect(
    payload: Json<HashMap<String, String>>,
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

#[utoipa::path(get, path="/api/.well-known/jwks",
    responses(
        (status = 200, description = "JSON Web Token Keys")
    )
)]
#[get("/jwks")]
pub async fn jwks(data: Data<AppState>) -> Result<impl Responder, ApiError> {
    let jwks = data.get_jwks().await?;
    Ok(Json(jwks))
}

#[get("/redirect")]
pub async fn redirect(
    query: Query<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<impl Responder, ApiError> {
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
            return Ok(get_appropriate_response_frontend(
                q.response_mode,
                &q.redirect_uri,
                &url_params,
            ));
        }
    }
    Ok(Json(FrontendRedirect::new(
        format!("{frontend_url}/notFound"),
    )))
}

#[get("/redirect/cancel")]
pub async fn redirect_canceled(
    query: Query<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<impl Responder, ApiError> {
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
        return Ok(get_appropriate_response_frontend(
            q.response_mode,
            &q.redirect_uri,
            &url_params,
        ));
    }
    Ok(Json(FrontendRedirect::new(
        format!("{frontend_url}/notFound"),
    )))
}

#[get("/redirect/default")]
pub async fn redirect_to_rp(
    request: HttpRequest,
    query: Query<AuthGetRequest>,
    state: Data<AppState>,
    user: Option<Identity>,
) -> std::result::Result<HttpResponse<EitherBody<()>>, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let iss = env::var("ISS_NAME").map_err(|_| ApiError::InternalError)?;
    let q = query.into_inner();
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
    let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
    Ok(Redirect::to(not_found_url).see_other().customize()
        .append_header((header::X_FRAME_OPTIONS, "deny")).respond_to(&request))
}
