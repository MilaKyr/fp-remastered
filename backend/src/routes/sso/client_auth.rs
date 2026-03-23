use std::collections::HashMap;
use actix_web::web::Data;
use actix_web_httpauth::extractors::basic::BasicAuth;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use uuid::Uuid;
use entity::sea_orm_active_enums::OidcAuthMethod;
use crate::AppState;
use crate::data_models::Client;
use crate::database::postgres::partial_models::ClientKeys;
use crate::errors::{DatabaseError, StateError, TokenError};
use std::str::FromStr;
use serde::{Deserialize, Serialize};

/**
Claims expected in client_assertion query parameter
*/
#[derive(Debug, Deserialize, Serialize)]
pub struct AuthClaims {
    iss: String,
    sub: String,
    aud: String,
    jti: String,
    exp: usize,
}


/**
Constructs decoding key based on authentication method
*/
fn get_decoding_key(client_keys: &String, auth_method: &OidcAuthMethod) -> Result<DecodingKey, TokenError> {
    if auth_method == &OidcAuthMethod::ClientSecretJwt {
        return Ok(DecodingKey::from_secret(client_keys.as_ref()))
    }
    DecodingKey::from_rsa_pem(client_keys.as_bytes()).map_err(|_| TokenError::ServerError)
}

/**
Validates client Jwt
*/
fn validate_jwt_authentication(backend_url: &String,
                               client_keys: &ClientKeys,
                               payload: &HashMap<String, String>) -> Result<(), TokenError> {
    // get client_assertion
    let client_assertion = payload.get("client_assertion")
        .ok_or(TokenError::InvalidClient)?;
    // get algorithm
    let alg = if client_keys.auth_method == OidcAuthMethod::ClientSecretJwt {
        Algorithm::HS256
    } else {
        Algorithm::RS256
    };
    // validation definition
    let mut validation = Validation::new(alg);
    // check that the audience if /token endpoint full address
    validation.set_audience(&[format!("{backend_url}/oauth/token")]);
    // check issuer and subject are client's ID
    validation.set_issuer(&[client_keys.id.to_string()]);
    validation.set_required_spec_claims(&["sub", &client_keys.id.to_string()]);
    let key_value = if client_keys.auth_method == OidcAuthMethod::ClientSecretJwt {
        client_keys.secret.clone()
    } else {client_keys.public_key.clone() };
    let decoding_key = get_decoding_key(&key_value, &client_keys.auth_method)?;
    let _ =
        jsonwebtoken::decode::<AuthClaims>(client_assertion, &decoding_key, &validation)
            .map_err(|_| TokenError::InvalidClient )?;
    Ok(())
}

/**
Gets client ID from the query parameters or Basic Auth header
*/
fn get_client_id(payload: &HashMap<String, String>, auth: &Option<BasicAuth>) -> Result<Uuid, TokenError> {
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
    Uuid::from_str(&id).map_err(|_| TokenError::InvalidClient)
}

/**
Verifies if secret match the one present in Basic Authorisation header
*/
fn check_secret_basic(client_keys: &ClientKeys, auth: &Option<BasicAuth>) -> Result<(), TokenError> {
    if let Some(auth_value) = auth {
        let client_secret = auth_value.password().ok_or(TokenError::InvalidClient)?;
        if client_secret.to_string() != client_keys.secret {
            return Err(TokenError::InvalidClient);
        }
        return Ok(());
    }
    Err(TokenError::InvalidClient)
}

/**
Verifies secret from the request body parameters
*/
fn check_secret_post(client_keys: &ClientKeys, payload: &HashMap<String, String>) -> Result<(), TokenError> {
    let client_secret = payload.get("client_secret").ok_or(TokenError::InvalidClient)?;
    if client_secret != &client_keys.secret {
        return Err(TokenError::InvalidClient);
    };
    Ok(())
}

/**
Verifies client based on registered verification method
*/
fn verify_auth_method(client_keys: &ClientKeys,
                      auth: &Option<BasicAuth>,
                      backend_url: &String,
                      payload: &HashMap<String, String>) -> Result<(), TokenError> {
    match client_keys.auth_method {
        OidcAuthMethod::ClientSecretBasic => check_secret_basic(&client_keys, &auth)?,
        OidcAuthMethod::ClientSecretPost => check_secret_post(&client_keys, &payload)?,
        _ => validate_jwt_authentication(backend_url, &client_keys, &payload)?
    }
    Ok(())
}

/**
Verifies client and return Client structure
*/
pub(crate) async fn token_client(
    payload: &HashMap<String, String>,
    data: &Data<AppState>,
    auth: Option<BasicAuth>,
    backend_url: &String,
) -> Result<Client, TokenError> {
    let redirect_uri = payload
        .get("redirect_uri")
        .ok_or(TokenError::InvalidRequest)?;
    let client_id = get_client_id(&payload, &auth)?;
    let client_keys = data
        .get_client_keys(&client_id)
        .await
        .map_err(|err| {
            match err {
                StateError::DatabaseError(DatabaseError::NotFound(_)) => TokenError::InvalidClient,
                _ => TokenError::ServerError,
            }
        })?;
    verify_auth_method(&client_keys, &auth, &backend_url, &payload)?;
    let client = Client {
        id: client_keys.id.clone(),
        secret: client_keys.secret.to_string(),
        redirect_uri: redirect_uri.to_string(),
    };
    data.validate_client_uri(&client)
        .await
        .map_err(|_| TokenError::InvalidRequest)?;
    Ok(client)
}

/**
Verifies client and returns RP's ID
*/
pub(crate) async fn client(
    payload: &HashMap<String, String>,
    data: &Data<AppState>,
    auth: Option<BasicAuth>,
    backend_url: &String,
) -> Result<Uuid, TokenError> {
    let client_id = get_client_id(&payload, &auth)?;
    let client_keys = data
        .get_client_keys(&client_id)
        .await
        .map_err(|err| match err {
            StateError::DatabaseError(DatabaseError::NotFound(_)) => TokenError::InvalidClient,
            _ => TokenError::ServerError,
        })?;
    verify_auth_method(&client_keys, &auth, &backend_url, &payload)?;
    Ok(client_id)
}


#[cfg(test)]
mod tests {
    use actix_web_httpauth::headers::authorization::Basic;
    use super::*;


    #[test]
    fn test_validate_jwt_authentication_secret() {
        let assertion = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiI3YjFlMzcwZS04ZWM1LTRkMzctOTQzMi1lZDg4MzE2MzRmODQiLCJhdWQiOiJiYWNrZW5kL29hdXRoL3Rva2VuIiwiaXNzIjoiN2IxZTM3MGUtOGVjNS00ZDM3LTk0MzItZWQ4ODMxNjM0Zjg0IiwiaWF0IjoxNTE2MjM5MDIyLCJqdGkiOiIyYWJhOGQyNy0zOTFlLTRkMTktYjlkMS1iYWE2NzZjMjFjMGUiLCJleHAiOjE4MzcyNzU4MjB9.5OXSJv_OxJrtlR4HnUbGgZN47VrhDYPjVzRhTL15-5c".to_string();
        let payload: HashMap<String, String> = vec![
            ("client_assertion".to_string(), assertion)
        ].into_iter().collect();
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretJwt,
        };
        let res = validate_jwt_authentication(&"backend".to_string(), &client_keys, &payload);
        assert!(res.is_ok());
    }

    #[test]
    fn test_validate_jwt_authentication_key() {
        let assertion = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiI3YjFlMzcwZS04ZWM1LTRkMzctOTQzMi1lZDg4MzE2MzRmODQiLCJhdWQiOiJiYWNrZW5kL29hdXRoL3Rva2VuIiwiaXNzIjoiN2IxZTM3MGUtOGVjNS00ZDM3LTk0MzItZWQ4ODMxNjM0Zjg0IiwiaWF0IjoxNTE2MjM5MDIyLCJqdGkiOiIyYWJhOGQyNy0zOTFlLTRkMTktYjlkMS1iYWE2NzZjMjFjMGUiLCJleHAiOjE4MzcyNzU4MjB9.ZvN5LAINUpbgGXbiVE3wJ6L7G7lduAfQoPJ94_GBzvSX1caWAIWDo_xPfoG2o71mhDPaUjqYfLpnwFY-8ND1h1CeyGE-qwPVDaLDxuFok84bwsp2GVbbcv14yvlTIV2vvm9KBgJJEzAPN06hkdAOD0z_b4690UOr7bSKQHMiOxdljDYaOjWBvsLdOl6FTf33B7Uj9ybiEYHonG9LSrLlVhTWDmC9k953cYcDtdhOUf-bRKbV7HB7I-1sUm5cFmucbNvZgCsMBU7lDjXNo-E9fsfUvYxrpRuqrw-DOfokj6izmVA7NMr2arKQA2T3dASZdalv5bUhA9afk0NGNLUV7Q".to_string();
        let payload: HashMap<String, String> = vec![
            ("client_assertion".to_string(), assertion)
        ].into_iter().collect();
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "-----BEGIN PUBLIC KEY-----\
            MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA3eQ4hPkY09cJEbfoPC7MB7y6L1ekg3gEhOOAZbR+Jqu8RDEdQwy1efOxwVDWZKhdFEtZH6878+e9NKVCWyOLCzp1jzPZAg2tB2pVS6v4x02d+zyZ3E3CGfgZqrxgXCPPAm5sTCk50VkFZ89EiBA5+yuALDYMR7/IgyyCqMUv5JeoAHvhj29BNWT2ZMAzqyJ8qcYCKahpGqRFHlfm2Zj0CEEz1QjMsmxQZFICVCqoPjy8880YP+06rkDePr3UVx3XWh/17OMcf0A3T2IPC1bE3vVLd0SG3og/cJGe4/ZStA/Dezu43QS16M/XespfWDswB1jmhr9fWr8IojPNdlS+gQIDAQAB\
            -----END PUBLIC KEY-----".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::PrivateKeyJwt,
        };
        let res = validate_jwt_authentication(&"backend".to_string(), &client_keys, &payload);
        assert!(res.is_ok());
    }

    #[test]
    fn test_get_client_id_from_payload_works() {
        let payload: HashMap<String, String> = vec![
            ("client_id".to_string(), "7b1e370e-8ec5-4d37-9432-ed8831634f84".to_string())
        ].into_iter().collect();
        let expected = Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap();
        let result = get_client_id(&payload, &None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn test_get_client_id_from_auth_works() {
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Secret Heart")));
        let expected = Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap();
        let result = get_client_id(&HashMap::new(), &Some(auth));
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn test_get_client_id_from_auth_fails_both_present_diff() {
        let payload: HashMap<String, String> = vec![
            ("client_id".to_string(), "7b1e370e-8ec5-4d37-9432-ed8831634f84".to_string())
        ].into_iter().collect();
        let auth = BasicAuth::from(Basic::new("76e1210bc-ea1b-4460-b435-6f4f39e2d9e0", Some("Secret Heart")));
        let result = get_client_id(&payload, &Some(auth));
        assert!(result.is_err());
    }

    #[test]
    fn test_get_client_id_from_auth_fails_both_present_works() {
        let payload: HashMap<String, String> = vec![
            ("client_id".to_string(), "7b1e370e-8ec5-4d37-9432-ed8831634f84".to_string())
        ].into_iter().collect();
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Secret Heart")));
        let expected = Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap();
        let result = get_client_id(&payload, &Some(auth));
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn test_get_client_id_from_auth_fails_none_present() {
        let result = get_client_id(&HashMap::new(), &None);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_client_id_fails_uuid() {
        let payload: HashMap<String, String> = vec![
            ("client_id".to_string(), "Turk".to_string())
        ].into_iter().collect();
        let result = get_client_id(&payload, &None);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_auth_method_secret_basic_works() {
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretBasic,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("a-string-secret-at-least-256-bits-long")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"".to_string(), &HashMap::new());
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_auth_method_secret_basic_fails() {
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretBasic,
        };
        let result = verify_auth_method(&client_keys, &None, &"".to_string(), &HashMap::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_auth_method_secret_basic_fails_wrong_secret() {
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretBasic,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Wrong secret, buddy")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"".to_string(), &HashMap::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_auth_method_secret_post_works() {
        let payload: HashMap<String, String> = vec![
            ("client_secret".to_string(), "a-string-secret-at-least-256-bits-long".to_string())
        ].into_iter().collect();
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretPost,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Wrong secret, buddy")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"".to_string(), &payload);
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_auth_method_secret_post_fails() {
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretPost,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Wrong secret, buddy")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"".to_string(), &HashMap::new());
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_auth_method_secret_post_fails_wrong_secret() {
        let payload: HashMap<String, String> = vec![
            ("client_secret".to_string(), "Another, and another wrong".to_string())
        ].into_iter().collect();
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretPost,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Wrong secret, buddy")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"".to_string(), &payload);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_auth_method_secret_jwt_works() {
        let assertion = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiI3YjFlMzcwZS04ZWM1LTRkMzctOTQzMi1lZDg4MzE2MzRmODQiLCJhdWQiOiJiYWNrZW5kL29hdXRoL3Rva2VuIiwiaXNzIjoiN2IxZTM3MGUtOGVjNS00ZDM3LTk0MzItZWQ4ODMxNjM0Zjg0IiwiaWF0IjoxNTE2MjM5MDIyLCJqdGkiOiIyYWJhOGQyNy0zOTFlLTRkMTktYjlkMS1iYWE2NzZjMjFjMGUiLCJleHAiOjE4MzcyNzU4MjB9.5OXSJv_OxJrtlR4HnUbGgZN47VrhDYPjVzRhTL15-5c".to_string();
        let payload: HashMap<String, String> = vec![
            ("client_assertion".to_string(), assertion)
        ].into_iter().collect();
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretJwt,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Wrong secret, buddy")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"backend".to_string(), &payload);
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_auth_method_secret_jwt_fails() {
        let assertion = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiI3YjFlMzcwZS04ZWM1LTRkMzctOTQzMi1lZDg4MzE2MzRmODQiLCJhdWQiOiJiYWNrZW5kL29hdXRoL3Rva2VuIiwiaXNzIjoiN2IxZTM3MGUtOGVjNS00ZDM3LTk0MzItZWQ4ODMxNjM0Zjg0IiwiaWF0IjoxNTE2MjM5MDIyLCJqdGkiOiIyYWJhOGQyNy0zOTFlLTRkMTktYjlkMS1iYWE2NzZjMjFjMGUiLCJleHAiOjE4MzcyNzU4MjB9.5OXSJv_OxJrtlR4HnUbGgZN47VrhDYPjVzRhTL15-5c".to_string();
        let payload: HashMap<String, String> = vec![
            ("client_assertion".to_string(), assertion)
        ].into_iter().collect();
        let client_keys = ClientKeys {
            id: Uuid::from_str("7b1e370e-8ec5-4d37-9432-ed8831634f84").unwrap(),
            public_key: "public_key".to_string(),
            secret: "a-string-secret-at-least-256-bits-long".to_string(),
            auth_method: OidcAuthMethod::ClientSecretJwt,
        };
        let auth = BasicAuth::from(Basic::new("7b1e370e-8ec5-4d37-9432-ed8831634f84", Some("Wrong secret, buddy")));
        let result = verify_auth_method(&client_keys, &Some(auth), &"backend_url".to_string(), &payload);
        assert!(result.is_err());
    }
}