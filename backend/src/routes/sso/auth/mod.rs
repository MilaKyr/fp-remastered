mod utils;

use crate::data_models::requsts::{AuthGetRequest, DisplayType, PromptType, ResponseMode, ResponseType};
use crate::errors::{ApiError, SSOError};
use crate::routes::sso::utils::{construct_url, duplicated_params, get_appropriate_response, redirect_to};
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Form, Query};
use actix_web::{get, post, HttpRequest, HttpResponse};
use std::collections::HashMap;
use actix_web::body::EitherBody;
use time::PrimitiveDateTime;
use url::Url;
use crate::data_models::pkce::PKCEMethod;
use crate::data_models::swagger::AuthoriseForm;
use crate::routes::sso::auth::utils::*;

/**
Handles authorisation request
* `request` - HTTPS request to use at redirect
* `auth_query` - Raw query parameters in request
* `data` - AppState
* `user` - optional user's identity (cookie)
*/
async fn handle_auth_request(
    request: &HttpRequest,
    auth_query: &HashMap<String, String>,
    data: &Data<AppState>,
    user: Option<Identity>,
) -> Result<HttpResponse<EitherBody<()>>, ApiError> {
    // get issuer to add to the redirection URL
    let iss = data.config.sso.iss.clone();
    // extract client_id and redirect_uri or redirect to frontend's NotFound page
    let client = match extract_client(&auth_query) {
        Some(client) => client,
        None => return Ok(redirect_to(request, &format!("{}/notFound", data.config.sso.frontend_url))),
    };
    // Authorise RP
    match data
        .authorised_client(&client.id, &client.redirect_url.to_string())
        .await
    {
        // If error, redirect to frontends Error page
        Err(_) => return Ok(redirect_to(request, &format!("{}/Error", data.config.sso.frontend_url))),
        Ok(exists) => {
            // if RP does not exist, redirect to frontend's Not Found page
            if !exists {
                return Ok(redirect_to(request, &format!("{}/notFound", data.config.sso.frontend_url)));
            }
        }
    }
    // get state value, if not present redirect to RP with error - invalid request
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
    // validate if prompt value is properly stated
    // https://openid.net/specs/openid-connect-core-1_0.html#AuthRequest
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
    // check if the rest of parameters is properly configured
    match valid_query_params(&auth_query) {
        Ok(()) => {
            // check if nonce is present, otherwise if OpenID was requested but nonce is either empty
            // short or has small entropy, return to RP with error - invalid request
            if let None = check_nonce(&auth_query) {
                return Ok(get_appropriate_response(
                    request,
                    auth_query.get("response_mode").cloned(),
                    &client.redirect_url.to_string(),
                    &[("error", "invalid_request"), ("iss", &*iss), ("state", &*state)],
                ));
            }
            // check if max_age parameter is present
            let max_age_opt = auth_query
                .get(&"max_age".to_string())
                .cloned()
                .and_then(|x| x.parse::<i64>().ok());
            let mut query = auth_query.clone();
            // verify if user's cookie is present
            if let Ok(user_id) = verify_user(&user, data).await {
                //if user exists, check when they were last time authentication
                let last_auth = data.get_user(&user_id).await?; //  should exist
                //calculate the difference in seconds between now and last time user was authenticated
                let now_odt = time::OffsetDateTime::now_utc();
                let sec_from_last_auth = PrimitiveDateTime::new(now_odt.date(), now_odt.time())
                    - last_auth.last_authenticated;
                // if max_age parameter is present and is greater than time from last authentication,
                // return max of the two
                let max_age = max_age_opt
                    .and_then(|val| {
                        if val > 0 && (val + 15) > sec_from_last_auth.whole_seconds() {
                            return Some(val.max(sec_from_last_auth.whole_seconds() * 2));
                        }
                        Some(val)
                    })
                    .unwrap_or(sec_from_last_auth.whole_seconds() * 2);
                // if max_max is smaller than time from last authentication,
                // and RP disallows to log in the user with prompt = None, redirect to RP with error - login required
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
                // if max_age is smaller, push to prompts Login
                if max_age < sec_from_last_auth.whole_seconds() {
                    prompt.push(PromptType::Login);
                }
                // check if consent already exists between the user and RP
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
                        // user is logged in and consent exists, but RP asks for login & consent,
                        // redirect to consent page with extra query parameter: login required.
                        query.insert("login_required".to_string(), "true".to_string());
                        let frontend_url = Url::parse_with_params(
                            &format!("{}/auth/oauth/authorise?", data.config.sso.frontend_url),
                            query,
                        )
                            .map_err(|_| ApiError::InternalError)?;
                        Ok(redirect_to(request, &frontend_url.to_string()))
                    } else if prompt.contains(&PromptType::Consent) {
                        // user is logged in and consent exists, but RP asks for consent,
                        // redirect to Consent page
                        let frontend_url = Url::parse_with_params(
                            &format!("{}/auth/oauth/authorise?", data.config.sso.frontend_url),
                            query,
                        )
                            .map_err(|_| ApiError::InternalError)?;
                        Ok(redirect_to(request, &frontend_url.to_string()))
                    } else {
                        // user is logged in, consent exists, but RP asks for login,
                        // redirect to Login page
                        let url = construct_url(
                            &format!(
                                "{}/login?callbackUrl={}/oauth/redirect/default",
                                data.config.sso.frontend_url,
                                data.config.sso.backend_url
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
                        // user has no consent, but RP asks not to ask for it,
                        // redirect to RP with error - consent required
                        return Ok(get_appropriate_response(
                            request,
                            auth_query.get("response_mode").cloned(),
                            &client.redirect_url.to_string(),
                            &[
                                ("error", "consent_required"),
                                ("iss", &*iss),
                                ("state", &*state),
                            ],
                        ))
                    } else if prompt.contains(&PromptType::Login) {
                        // if RP asks for login, add extra query parameter
                        query.insert("login_required".to_string(), "true".to_string());
                    }
                    // redirect to consent page on the frontend
                    let frontend_url = Url::parse_with_params(
                        &format!("{}/auth/oauth/authorise?", data.config.sso.frontend_url),
                        query,
                    )
                        .map_err(|_| ApiError::InternalError)?;
                    Ok(redirect_to(request, &frontend_url.to_string()))
                }

            } else {  // Anonymous user
                // if Prompt should not be shown, but user is not logged in, redirect to RP page
                // with error - login required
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
                // remove login prompt if present, as user still be redirected to log in
                if let Some(prompt) = query.get_mut("prompt") {
                    *prompt = prompt.replace("login", "");
                    *prompt = prompt.trim().to_string();
                    if prompt.is_empty() {
                        query.remove("prompt");
                    }
                }
                // same with max_age, whatever the value, the user will authorise anyway
                if max_age_opt == Some(0) {
                    query.insert("max_age".to_string(), i32::MAX.to_string());
                }
                // redirect to login page on frontend
                let frontend_url = Url::parse_with_params(
                    &format!("{}/login?callbackUrl={}/oauth/authorise",
                             data.config.sso.frontend_url,
                             data.config.sso.backend_url
                    ),
                    query,
                )
                    .map_err(|_| ApiError::InternalError)?;
                Ok(redirect_to(request, &frontend_url.to_string()))
            }
        }
        // if error
        Err(err) => {
            let mut query_params = vec![("iss", &*iss), ("state", &*state)];
            match err {
                SSOError::InvalidScope | SSOError::UnsupportedResponseType => {
                    // redirect to frontend NotFound page
                    return Ok(redirect_to(request, &format!("{}/notFound", data.config.sso.frontend_url)));
                }
                // Redirect to RP page with error
                SSOError::RegistrationNotSupported => {
                    query_params.insert(0, ("error", "registration_not_supported"));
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
    // check if parameters are not duplicated
    if duplicated_params(&queries) {
        return Ok(redirect_to(&request, &format!("{}/notFound", data.config.sso.frontend_url)));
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
    // check if parameters are not duplicated
    if duplicated_params(&queries) {
        return Ok(redirect_to(&request, &format!("{}/notFound", data.config.sso.frontend_url)));
    }
    handle_auth_request(&request, &queries.into_iter().collect(), &data, user).await
}
