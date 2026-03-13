use crate::data_models::requsts::ResponseMode;
use crate::data_models::Client;
use crate::errors::{DatabaseError, StateError, TokenError};
use crate::routes::token::AuthClaims;
use crate::state::AppState;
use actix_web::web::{Data, Redirect};
use actix_web_httpauth::extractors::basic::BasicAuth;
use entity::sea_orm_active_enums::OidcAuthMethod;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use std::collections::HashMap;
use std::str::FromStr;
use actix_web::{HttpRequest, HttpResponse, Responder};
use actix_web::body::EitherBody;
use actix_web::http::header;
use actix_web::http::header::{CacheControl, CacheDirective, HeaderValue, PRAGMA};
use url::Url;
use uuid::Uuid;
use crate::database::postgres::partial_models::ClientKeys;

fn get_decoding_key(client_keys: &String, auth_method: &OidcAuthMethod) -> Result<DecodingKey, TokenError> {
    if auth_method == &OidcAuthMethod::ClientSecretJwt {
        return Ok(DecodingKey::from_secret(client_keys.as_ref()))
    } 
    DecodingKey::from_rsa_pem(client_keys.as_bytes()).map_err(|_| TokenError::ServerError)
}

fn validate_jwt_authentication(backend_url: &String, client_keys: &ClientKeys, 
                               client_id: &String, client_assertion: &String) -> Result<(), TokenError> {
    let alg = if client_keys.auth_method == OidcAuthMethod::ClientSecretJwt {
        Algorithm::HS256
    } else {
        Algorithm::RS256
    };
    let mut validation = Validation::new(alg);
    validation.set_audience(&[format!("{backend_url}/oauth/token")]);
    validation.set_issuer(&[client_id.to_string()]);
    validation.set_required_spec_claims(&["sub", &client_id.to_string()]);
    let key_value = if client_keys.auth_method == OidcAuthMethod::ClientSecretJwt {
        client_keys.secret.clone()
    } else {client_keys.public_key.clone() };
    let decoding_key = get_decoding_key(&key_value, &client_keys.auth_method)?;
    let _ =
        jsonwebtoken::decode::<AuthClaims>(client_assertion, &decoding_key, &validation)
            .map_err(|_| TokenError::InvalidClient)?;
    Ok(())
}

pub(crate) async fn token_client(
    payload: &HashMap<String, String>,
    data: &Data<AppState>,
    auth: Option<BasicAuth>,
    backend_url: &String,
) -> Result<Client, TokenError> {
    let redirect_uri = payload
        .get("redirect_uri")
        .ok_or(TokenError::InvalidRequest)?;
    let body_param = payload.get("client_id").cloned();
    let auth_param = auth.as_ref().and_then(|value| Some(value.user_id().to_string()));
    // if both are empty, client is not authorised
    if body_param.is_none() && auth_param.is_none() {
        return Err(TokenError::InvalidClient);
    }
    // if both provided, but not the same, client is bot authorised
    if body_param.is_some() && auth_param.is_some() && body_param != auth_param {
        return Err(TokenError::InvalidClient);
    }
    let id = body_param.unwrap_or_else(|| auth_param.unwrap());
    let client_id = Uuid::from_str(&id).map_err(|_| TokenError::InvalidClient)?;
    let client_keys = data
        .get_client_keys(&client_id)
        .await
        .map_err(|err| {
            match err {
                StateError::DatabaseError(DatabaseError::NotFound(_)) => TokenError::InvalidClient,
                _ => TokenError::ServerError,
            }
        })?;
    match client_keys.auth_method {
        OidcAuthMethod::ClientSecretBasic => {
            if let Some(auth_value) = auth {
                let secret = auth_value.password().ok_or(TokenError::InvalidClient)?;
                if secret != client_keys.secret {
                    return Err(TokenError::InvalidClient);
                }
            }
        }
        OidcAuthMethod::ClientSecretPost => {
            let client_secret = payload
                .get("client_secret")
                .ok_or(TokenError::InvalidClient)?;
            if client_secret != &client_keys.secret {
                return Err(TokenError::InvalidClient);
            }
        }
        _ => {
            let client_assertion = payload
                .get("client_assertion")
                .ok_or(TokenError::InvalidClient)?;
            validate_jwt_authentication(backend_url, &client_keys, &client_id.to_string(), client_assertion)?;
        }
    }
    let client = Client {
        id: client_id,
        secret: client_keys.secret.to_string(),
        redirect_uri: redirect_uri.to_string(),
    };
    data.validate_client_uri(&client)
        .await
        .map_err(|_| TokenError::InvalidRequest)?;
    Ok(client)
}

pub(crate) async fn client(
    payload: &HashMap<String, String>,
    data: &Data<AppState>,
    auth: Option<BasicAuth>,
    backend_url: &String,
) -> Result<Uuid, TokenError> {
    let body_param = payload.get("client_id").cloned();
    let auth_param = auth.as_ref().and_then(|value| Some(value.user_id().to_string()));
    // if both are empty, client is bot authorised
    if body_param.is_none() && auth_param.is_none() {
        return Err(TokenError::InvalidClient);
    }
    // if both provided, but not the same, client is bot authorised
    if body_param.is_some() && auth_param.is_some() && body_param != auth_param {
        return Err(TokenError::InvalidClient);
    }
    let id = body_param.unwrap_or_else(|| auth_param.unwrap());
    let client_id = Uuid::from_str(&id).map_err(|_| TokenError::InvalidClient)?;
    let client_keys = data
        .get_client_keys(&client_id)
        .await
        .map_err(|err| match err {
            StateError::DatabaseError(DatabaseError::NotFound(_)) => TokenError::InvalidClient,
            _ => TokenError::ServerError,
        })?;
    match client_keys.auth_method {
        OidcAuthMethod::ClientSecretBasic => {
            match auth {
                Some(auth_value) => {
                    let client_secret = auth_value.password().ok_or(TokenError::InvalidClient)?;
                    if client_secret.to_string() != client_keys.secret {
                        return Err(TokenError::InvalidClient);
                    }

                },
                None => return Err(TokenError::InvalidClient)
            }
        }
        OidcAuthMethod::ClientSecretPost => {
            let client_secret = payload
                .get("client_secret")
                .ok_or(TokenError::InvalidClient)?;
            if client_secret != &client_keys.secret {
                return Err(TokenError::InvalidClient);
            }
        }
        _ => {
            let client_assertion = payload
                .get("client_assertion")
                .ok_or(TokenError::InvalidClient)?;
            validate_jwt_authentication(backend_url, &client_keys, &client_id.to_string(), client_assertion)?;
        }
    }
    Ok(client_id)
}


fn get_url_query(url: &mut Url, params: &[(&str, &str)]) {
    for (p, q) in params {
        url.query_pairs_mut().append_pair(p, &q);
    }
}

pub fn construct_url(host: &String, params: &[(&str, &str)]) -> String {
    let mut url = Url::parse(&host).expect("Bad host in URL");
    get_url_query(&mut url, params);
    url.to_string()
}

pub fn get_appropriate_response(
    request: &HttpRequest,
    response_mode: Option<String>,
    uri: &String,
    params: &[(&str, &str)],
) -> HttpResponse<EitherBody<()>> {
    let response_mode_type = response_mode
        .and_then(|v| Some(ResponseMode::from_str(&v).ok()))
        .flatten();
    if let Some(response_mode) = response_mode_type {
        if response_mode == ResponseMode::Fragment {
            let url = construct_url(uri, params);
            let fragment_url = url.replace("?", "#");
            return redirect_to(request, &fragment_url);
        }
    }
    redirect_to(request, &construct_url(uri, params))
}

pub fn duplicated_params(values: &Vec<(String, String)>) -> bool {
    let mut cnts = HashMap::new();
    for val in values.iter() {
        match cnts.get(&val.0) {
            Some(_) => return true,
            None => { let _ = cnts.insert(val.0.clone(), 1); },
        }
    }
    false
}

pub fn redirect_to(request: &HttpRequest, url: &String) -> HttpResponse<EitherBody<()>> {
    Redirect::to(format!("{}#_", url.to_string()))
        .see_other()
        .customize()
        .append_header((header::X_FRAME_OPTIONS, HeaderValue::from_static("deny")))
        .append_header((header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")))
        .append_header(CacheControl(vec![CacheDirective::NoStore]))
        .append_header((PRAGMA, HeaderValue::from_static("no_store")))
        .respond_to(request)
}


#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use super::*;

    #[derive(Clone, Eq, PartialEq, Debug)]
    pub struct AppState {}
    
    impl AppState {
        pub async fn get_client_keys(&self) -> ClientKeys {
            ClientKeys {
                id: Uuid::new_v4(),
                public_key: "public_key".to_string(),
                secret: "secret".to_string(),
                auth_method: OidcAuthMethod::ClientSecretBasic,
            }
        }
    }
    #[test]
    fn test_duplicated_params_exists() {
        let exists = duplicated_params(&vec![("a".to_string(), "1".to_string()),
                                         ("a".to_string(), "2".to_string()),
                                         ("b".to_string(), "3".to_string())]);
        assert!(exists)
    }

    #[test]
    fn test_duplicated_params_not_exists() {
        let exists = duplicated_params(&vec![("a".to_string(), "1".to_string()),
                                             ("b".to_string(), "3".to_string())]);
        assert!(!exists)
    }
    
    #[test]
    fn test_construct_url() {
        let url = construct_url(&"http://127.0.0.1/api".to_string(), &[("a", "1"), ("b", "2"), ("c", "3")]);
        assert!(url.starts_with("http://127.0.0.1/api?a=1&b=2&c=3"));
    }

}