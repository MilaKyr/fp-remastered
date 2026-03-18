use crate::data_models::is_valid_scope;
use crate::data_models::requsts::{AuthGetRequest, DisplayType, PromptType, ResponseMode, ResponseType};
use crate::errors::{ApiError, SSOError};
use crate::routes::sso::utils::{construct_url, duplicated_params, get_appropriate_response, redirect_to};
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Form, Query};
use actix_web::{get, post, HttpRequest, HttpResponse};
use base64::engine::general_purpose;
use base64::Engine;
use std::borrow::Cow;
use std::collections::HashMap;
use std::env;
use std::str::FromStr;
use actix_web::body::EitherBody;
use time::PrimitiveDateTime;
use url::Url;
use uuid::Uuid;
use crate::data_models::pkce::PKCEMethod;
use crate::data_models::swagger::AuthoriseForm;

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
    if redirect_url.scheme() != "https" {
        return None;
    }
    Some(AuthClientCredentials {
        id: client_uuid,
        redirect_url,
    })
}

fn shannon_entropy(s: &String) -> f32 {
    let n = s.len() as f32;
    if n == 0.0 {
        return 0.0;
    }
    let mut hm = HashMap::new();
    for c in s.chars() {
        hm.entry(c).and_modify(|v| *v += 1).or_insert(1);
    }
    if hm.len() == 1 {
        return 0.0;
    }
    let mut entropy = 0.0;
    for cnt in hm.values() {
        let prob = *cnt as f32 / n;
        entropy -= prob * prob.log2();
    }
    entropy
}

fn max_shannon_entropy(n: f32) -> f32 {
    let prob = 1.0 / n;
    prob * prob.log2() * n * -1.0
}

fn entropy_average_up(value: &String) -> bool {
    let max_entropy = max_shannon_entropy(value.len() as f32);
    let current_entropy = shannon_entropy(value);
    current_entropy >= max_entropy / 2.0
}

fn get_state(auth_query: &HashMap<String, String>) -> Option<String> {
    let state = auth_query.get(&"state".to_string())?;
    if state.is_empty() || state == &"state".to_string() || state.len() < 4 || !entropy_average_up(state)
    {
        return None;
    }
    Some(state.clone())
}

fn check_nonce(auth_query: &HashMap<String, String>) -> Option<String> {
    let scopes = auth_query.get(&"scope".to_string())?;
    if scopes.contains("openid") {
        let nonce = auth_query.get(&"nonce".to_string())?;
        if nonce.is_empty() || nonce == &"nonce".to_string() || nonce.len() < 4 || !entropy_average_up(nonce) {
            return None;
        }
        return Some(nonce.clone())
    }
    Some("nonce not required".to_string())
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
            "id_scope" => {
                if !is_valid_scope(value) {
                    return Err(SSOError::InvalidScope);
                }
            }
            "scope" => {
                if !is_valid_scope(value) {
                    return Err(SSOError::InvalidScope);
                }
            }
            "response_type" => { let _ = ResponseType::from_str(value)?; },
            "code_challenge_method" => {
                if value != &"S256".to_string() {
                    return Err(SSOError::InvalidRequest);
                }
            }
            "registration" => return Err(SSOError::RegistrationNotSupported),
            _ => {}
        }
    }
    if let None = auth_query.get("code_challenge") {
        return Err(SSOError::InvalidRequest)
    };
    if let None = auth_query.get("response_type") {
        return Err(SSOError::InvalidRequest)
    };
    Ok(())
}



async fn handle_auth_request(
    request: &HttpRequest,
    auth_query: &HashMap<String, String>,
    data: &Data<AppState>,
    user: Option<Identity>,
) -> Result<HttpResponse<EitherBody<()>>, ApiError> {
    let iss = env::var("ISS_NAME").map_err(|_| ApiError::InternalError)?;
    let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
    let backend_url = env::var("BACKEND_URL").map_err(|_| ApiError::InternalError)?;
    let client = match extract_client(&auth_query) {
        Some(client) => client,
        None => {
            let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
            return Ok(redirect_to(request, &not_found_url));
        }
    };
    match data
        .authorised_client(&client.id, &client.redirect_url.to_string())
        .await
    {
        Err(_) => {
            let url = Cow::Owned(format!("{frontend_url}/Error"));
            return Ok(redirect_to(request, &url))
        }
        Ok(exists) => {
            if !exists {
                let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
                return Ok(redirect_to(request, &not_found_url));
            }
        }
    }
    let state = match get_state(&auth_query) {
        Some(state) => state,
        None => {
            return Ok(get_appropriate_response(
                request,
                auth_query.get("response_mode").cloned(),
                &client.redirect_url.to_string(),
                &[("error", "invalid_request"), ("iss", &*iss)],
            ));
        }
    };
    if let None = check_nonce(&auth_query) {
        return Ok(get_appropriate_response(
                request,
                auth_query.get("response_mode").cloned(),
                &client.redirect_url.to_string(),
                &[("error", "invalid_request"), ("iss", &*iss), ("state", &*state)],
            ));
    }
    let mut prompt = match get_prompts(&auth_query) {
        Ok(prompts) => prompts,
        Err(_) => {
            return Ok(get_appropriate_response(
                request,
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
                        request,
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
                            request,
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
                        Ok(redirect_to(request, &frontend_url.to_string()))
                    } else if prompt.contains(&PromptType::Consent) {
                        // user is logged in and consent exists, but RP asks for consent
                        let frontend_url = Url::parse_with_params(
                            &format!("{frontend_url}/auth/oauth/authorise?"),
                            query,
                        )
                        .map_err(|_| ApiError::InternalError)?;
                        Ok(redirect_to(request, &frontend_url.to_string()))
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
                        Ok(redirect_to(request, &url))
                    }
                } else {
                    // user is logged in, but consent wasn't given
                    if prompt.contains(&PromptType::None) {
                        // user has no consent, but RP asks not to ask for it
                        return Ok(get_appropriate_response(
                            request,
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
                    Ok(redirect_to(request, &frontend_url.to_string()))
                }
            } else {
                if prompt.contains(&PromptType::None) {
                    let url_params = vec![
                        ("error", "login_required"),
                        ("state", &*state),
                        ("iss", &*iss),
                    ];
                    return Ok(get_appropriate_response(
                        request,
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
                Ok(redirect_to(request, &frontend_url.to_string()))
            }
        }
        Err(err) => {

            let mut query_params = vec![("iss", &*iss), ("state", &*state)];
            match err {
                SSOError::RegistrationNotSupported => {
                    query_params.insert(0, ("error", "registration_not_supported"));
                }
                SSOError::InvalidScope | SSOError::UnsupportedResponseType => {

                    let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
                    return Ok(redirect_to(request, &not_found_url));
                }
                SSOError::InvalidRequest => {
                    query_params.insert(0, ("error", "invalid_request"));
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
                request,
                auth_query.get("response_mode").cloned(),
                &client.redirect_url.to_string(),
                &query_params,
            ))
        }
    }
}

#[utoipa::path(
    description="Authorisation endpoint",
    summary="Authorisation for Authorisation Code flow",
    context_path = "/oauth",
    tag="Single-Sign On",
    params(
        ("response_type" = ResponseType, Query, description = "Authorisation flow: code"),
        ("client_id" = String, Query, description = "Your client ID from Noone.click"),
        ("redirect_uri" = String, Query, description = "Redirection URI. **Must be registered in the dashboard beforehand and use HTTPS schema**"),
        ("scope" = String, Query, description = "White-space separated list of available scopes. **Warning! Any unregistered previously scope will be ignored**"),
        ("code_challenge" = String, Query, description = "A challenge derived from the code verifier that is sent in the authorization request, to be verified against later."),
        ("code_challenge_method" = PKCEMethod, Query, description = "A method that was used to derive code challenge."),
        ("id_scope" = Option<String>, Query, description = "White-space separated list of available scopes returned in the ID token", nullable),
        ("state" = Option<String>, Query, description = "Opaque value used to maintain state between the request and the callback. Typically, Cross-Site Request Forgery (CSRF, XSRF) mitigation is done by cryptographically binding the value of this parameter with a browser cookie."),
        ("response_mode" = Option<ResponseMode>, Query, description = "Mechanism to be used for returning parameters from the Authorization Endpoint. Available options: query, fragment. Null defaults to query", example="query", nullable),
        ("nonce" = Option<String>, Query, description = "Value used to associate session with an ID Token, and to mitigate replay attacks. MUST be used when `openid` scope is selected", nullable),
        ("display" = Option<DisplayType>, Query, description = "Method to display the authentication and consent user interface pages to the End-Use. Implements only pages for now", nullable),
        ("prompt" = Option<PromptType>, Query, description = "Space-delimited, case-sensitive list of ASCII string values that specifies if to prompt the End-User for reauthentication and consent", nullable),
        ("max_age" = Option<u32>, Query, description = "Maximum Authentication Age. Specifies the allowable elapsed time in seconds since the last time the End-User was actively authenticated. If the elapsed time is greater than this value, the Noone.click will attempt to actively re-authenticate the End-Use", nullable),
    ),
)]
#[get("/authorise")]
pub async fn authorize_client_get(
    request: HttpRequest,
    auth_query: Query<Vec<(String, String)>>,
    data: Data<AppState>,
    user: Option<Identity>,
) -> Result<HttpResponse<EitherBody<()>>, ApiError> {
    let queries = auth_query.into_inner();
    if duplicated_params(&queries) {
        let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
        let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
        return Ok(redirect_to(&request, &not_found_url));
    }
    handle_auth_request(&request, &queries.into_iter().collect(), &data, user).await
}

#[utoipa::path(
    description="Authorisation endpoint",
    summary="Authorisation for Authorisation Code flow",
    tag="Single-Sign On",
    context_path = "/oauth",
    request_body(content=AuthoriseForm, content_type = "application/x-www-form-urlencoded"),
    responses(
        (status = 303, description = "Redirect")
    )
)]
#[post("/authorise")]
pub async fn authorize_client(
    request: HttpRequest,
    payload: Form<Vec<(String, String)>>,
    data: Data<AppState>,
    user: Option<Identity>,
) -> Result<HttpResponse<EitherBody<()>>, ApiError> {
    let queries = payload.into_inner();
    if duplicated_params(&queries) {
        let frontend_url = env::var("FRONTEND_URL").map_err(|_| ApiError::InternalError)?;
        let not_found_url = Cow::Owned(format!("{frontend_url}/notFound"));
        return Ok(redirect_to(&request, &not_found_url));
    }
    handle_auth_request(&request, &queries.into_iter().collect(), &data, user).await
}
