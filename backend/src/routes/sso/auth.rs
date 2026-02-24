use crate::data_models::is_validate_scope;
use crate::data_models::requsts::{AuthGetRequest, PromptType, ResponseType};
use crate::errors::{ApiError, SSOError};
use crate::routes::sso::utils::{construct_url, get_appropriate_response};
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Form, Query, Redirect};
use actix_web::{get, post};
use base64::engine::general_purpose;
use base64::Engine;
use std::borrow::Cow;
use std::collections::HashMap;
use std::env;
use std::str::FromStr;
use time::PrimitiveDateTime;
use url::Url;
use uuid::Uuid;

fn decode_from_urlencoded(input: &String) -> String {
    match general_purpose::STANDARD.decode(input) {
        Ok(s) => String::from_utf8(s).unwrap_or(input.to_owned()),
        Err(_) => input.clone(),
    }
}

#[derive(Debug)]
pub struct AuthClientCredentials {
    id: Uuid,
    redirect_url: Url,
}
fn extract_client(auth_query: &HashMap<String, String>) -> Option<AuthClientCredentials> {
    let client_id = auth_query.get(&"client_id".to_string())?;
    let client_uuid = Uuid::from_str(&client_id).ok()?;
    let redirect_uri = auth_query.get(&"redirect_uri".to_string())?;
    let redirect_url = Url::parse(&*decode_from_urlencoded(redirect_uri)).ok()?;
    Some(AuthClientCredentials {
        id: client_uuid,
        redirect_url,
    })
}

fn get_state(auth_query: &HashMap<String, String>) -> Option<String> {
    let state = auth_query.get(&"state".to_string())?;
    // TODO check for entropy
    Some(state.clone())
}

fn get_prompts(auth_query: &HashMap<String, String>) -> Result<Vec<PromptType>, SSOError> {
    match auth_query.get("prompt") {
        Some(value) => {
            let mut contains_none = false;
            let mut variants = vec![];
            for v in value.split_ascii_whitespace() {
                if let Ok(ok) = PromptType::from_str(v) {
                    variants.push(ok);
                    if ok == PromptType::None {
                        contains_none = true;
                    }
                }
            }
            if contains_none && variants.len() > 1 {
                return Err(SSOError::InvalidRequest);
            }
            Ok(variants)
        }
        None => Ok(vec![]),
    }
}

fn valid_query_params(auth_query: &HashMap<String, String>) -> Result<(), SSOError> {
    for (key, value) in auth_query.iter() {
        match key.as_str() {
            "scope" => {
                if !is_validate_scope(value) {
                    return Err(SSOError::InvalidScope);
                }
            }
            "response_type" => {
                if let Err(_) = ResponseType::from_str(value) {
                    return Err(SSOError::UnsupportedResponseType);
                }
            }
            "code_challenge_method" => {
                if value != &"S256".to_string() {
                    return Err(SSOError::InvalidRequest);
                }
            }
            "registration" => return Err(SSOError::RegistrationNotSupported),
            _ => {}
        }
    }
    Ok(())
}

async fn handle_auth_request(
    auth_query: &HashMap<String, String>,
    data: &Data<AppState>,
    user: Option<Identity>,
) -> Result<Redirect, ApiError> {
    let iss = env::var("ISS_NAME").map_err(|_| ApiError::InternalError)?;
    let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
    let backend_url = env::var("BACKEND_URL").map_err(|_| ApiError::InternalError)?;
    let client = match extract_client(&auth_query) {
        Some(client) => client,
        None => {
            let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
            return Ok(Redirect::to(not_found_url).see_other());
        }
    };
    match data
        .authorised_client(&client.id, &client.redirect_url.to_string())
        .await
    {
        Err(_) => {
            let url = Cow::Owned(format!("{frontend_url}/Error"));
            return Ok(Redirect::to(url).see_other());
        }
        Ok(exists) => {
            if !exists {
                let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
                return Ok(Redirect::to(not_found_url).see_other());
            }
        }
    }
    let state = match get_state(&auth_query) {
        Some(state) => state,
        None => {
            return Ok(get_appropriate_response(
                auth_query.get("response_mode").cloned(),
                &client.redirect_url.to_string(),
                &[("error", "invalid_request"), ("iss", &*iss)],
            ));
        }
    };
    let mut prompt = match get_prompts(&auth_query) {
        Ok(prompts) => prompts,
        Err(_) => {
            return Ok(get_appropriate_response(
                auth_query.get("response_mode").cloned(),
                &client.redirect_url.to_string(),
                &[
                    ("error", "invalid_request"),
                    ("iss", &*iss),
                    ("state", &*state),
                ],
            ));
        }
    };
    match valid_query_params(&auth_query) {
        Ok(()) => {
            let max_age_opt = auth_query
                .get(&"max_age".to_string())
                .cloned()
                .and_then(|x| x.parse::<i64>().ok());
            let mut query = auth_query.clone();
            if let Ok(user_id) = verify_user(&user, data).await {
                let last_auth = data.get_user(&user_id).await?; //  should exist
                let now_odt = time::OffsetDateTime::now_utc();
                let sec_from_last_auth = PrimitiveDateTime::new(now_odt.date(), now_odt.time())
                    - last_auth.last_authenticated;
                let max_age = max_age_opt
                    .and_then(|val| {
                        if val > 0 && (val + 15) > sec_from_last_auth.whole_seconds() {
                            return Some(val.max(sec_from_last_auth.whole_seconds() * 2));
                        }
                        Some(val)
                    })
                    .unwrap_or(sec_from_last_auth.whole_seconds() * 2);
                if max_age < sec_from_last_auth.whole_seconds()
                    && prompt.contains(&PromptType::None)
                {
                    return Ok(get_appropriate_response(
                        auth_query.get("response_mode").cloned(),
                        &client.redirect_url.to_string(),
                        &[
                            ("error", "login_required"),
                            ("iss", &*iss),
                            ("state", &*state),
                        ],
                    ));
                }
                if max_age < sec_from_last_auth.whole_seconds() {
                    prompt.push(PromptType::Login);
                }
                if let Some(consent_id) = data.get_consent_if_exists(&user_id, &client.id).await {
                    if !prompt.contains(&PromptType::Consent)
                        && !prompt.contains(&PromptType::Login)
                    {
                        // User is logged in and previously granted consent, redirecting to RP
                        let auth_req = AuthGetRequest::from(auth_query);
                        data.save_auth_request(&auth_req).await?;
                        let code = data.get_auth_code(consent_id).await?;
                        let url_params = vec![
                            ("code", &*code),
                            ("state", &*auth_req.state),
                            ("iss", &*iss),
                        ];
                        Ok(get_appropriate_response(
                            auth_query.get("response_mode").cloned(),
                            &auth_req.redirect_uri,
                            &url_params,
                        ))
                    } else if prompt.contains(&PromptType::Consent)
                        && prompt.contains(&PromptType::Login)
                    {
                        // user is logged in and consent exists, but RP asks for login & consent
                        query.insert("login_required".to_string(), "true".to_string());
                        let frontend_url = Url::parse_with_params(
                            &format!("{frontend_url}/auth/oauth/authorise?"),
                            query,
                        )
                        .map_err(|_| ApiError::InternalError)?;
                        Ok(Redirect::to(frontend_url.to_string()).see_other())
                    } else if prompt.contains(&PromptType::Consent) {
                        // user is logged in and consent exists, but RP asks for consent
                        let frontend_url = Url::parse_with_params(
                            &format!("{frontend_url}/auth/oauth/authorise?"),
                            query,
                        )
                        .map_err(|_| ApiError::InternalError)?;
                        Ok(Redirect::to(frontend_url.to_string()).see_other())
                    } else {
                        // user is logged in, consent exists, but RP asks for login
                        let url = construct_url(
                            &format!(
                                "{frontend_url}/login?callbackUrl={backend_url}/oauth/redirect/default"
                            ),
                            &auth_query
                                .into_iter()
                                .map(|(k, v)| (k.as_str(), v.as_str()))
                                .collect::<Vec<(&str, &str)>>(),
                        );
                        Ok(Redirect::to(url).see_other())
                    }
                } else {
                    // user is logged in, but not consent exists
                    if prompt.contains(&PromptType::None) {
                        // user has no consent, but RP asks not to ask for it
                        return Ok(get_appropriate_response(
                            auth_query.get("response_mode").cloned(),
                            &client.redirect_url.to_string(),
                            &[
                                ("error", "consent_required"),
                                ("iss", &*iss),
                                ("state", &*state),
                            ],
                        ));
                    } else if prompt.contains(&PromptType::Login) {
                        query.insert("login_required".to_string(), "true".to_string());
                    }
                    let frontend_url = Url::parse_with_params(
                        &format!("{frontend_url}/auth/oauth/authorise?"),
                        query,
                    )
                    .map_err(|_| ApiError::InternalError)?;
                    Ok(Redirect::to(frontend_url.to_string()).see_other())
                }
            } else {
                if prompt.contains(&PromptType::None) {
                    let url_params = vec![
                        ("error", "login_required"),
                        ("state", &*state),
                        ("iss", &*iss),
                    ];
                    return Ok(get_appropriate_response(
                        auth_query.get("response_mode").cloned(),
                        &client.redirect_url.to_string(),
                        &url_params,
                    ));
                }
                if let Some(prompt) = query.get_mut("prompt") {
                    *prompt = prompt.replace("login", "");
                    *prompt = prompt.trim().to_string();
                    if prompt.is_empty() {
                        query.remove("prompt");
                    }
                }
                if max_age_opt == Some(0) {
                    query.insert("max_age".to_string(), i32::MAX.to_string());
                }
                let frontend_url = Url::parse_with_params(
                    &format!("{frontend_url}/login?callbackUrl={backend_url}/oauth/authorise"),
                    query,
                )
                .map_err(|_| ApiError::InternalError)?;
                Ok(Redirect::to(frontend_url.to_string()).see_other())
            }
        }
        Err(err) => {
            let mut query_params = vec![("iss", &*iss), ("state", &*state)];
            match err {
                SSOError::RegistrationNotSupported => {
                    query_params.insert(0, ("error", "registration_not_supported"));
                }
                SSOError::InvalidScope => {
                    query_params.insert(0, ("error", "invalid_scope"));
                }
                SSOError::InvalidRequest => {
                    query_params.insert(0, ("error", "invalid_request"));
                }
                SSOError::UnsupportedResponseType => {
                    query_params.insert(0, ("error", "unsupported_response_type"));
                }
                SSOError::UnauthorizedClient => {
                    query_params.insert(0, ("error", "unauthorized_client"));
                }
                SSOError::RequestNotSupported => {
                    query_params.insert(0, ("error", "request_not_supported"));
                }
                SSOError::RequestUriNotSupported => {
                    query_params.insert(0, ("error", "request_uri_not_supported"));
                }
                _ => unreachable!(),
            }
            Ok(get_appropriate_response(
                auth_query.get("response_mode").cloned(),
                &client.redirect_url.to_string(),
                &query_params,
            ))
        }
    }
}

#[utoipa::path(
    post,
    path = "authorise/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    request_body=AuthGetRequest,
    responses(
        (status = 200, description = "Authorizes the client", body=AuthResponse)
    )
)]
#[get("/authorise")]
pub async fn authorize_client_get(
    auth_query: Query<HashMap<String, String>>,
    data: Data<AppState>,
    user: Option<Identity>,
) -> Result<Redirect, ApiError> {
    handle_auth_request(&auth_query.into_inner(), &data, user).await
}

#[utoipa::path(
    post,
    path = "authorise/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    request_body=AuthRequest,
    responses(
        (status = 200, description = "Authorizes the client", body=AuthResponse)
    )
)]
#[post("/authorise")]
pub async fn authorize_client(
    payload: Form<HashMap<String, String>>,
    data: Data<AppState>,
    user: Option<Identity>,
) -> Result<Redirect, ApiError> {
    handle_auth_request(&payload.into_inner(), &data, user).await
}
