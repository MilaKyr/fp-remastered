use std::collections::HashSet;
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use crate::data_models::pkce::PKCE;
use utoipa::ToSchema;
use crate::data_models::{Client, TokenType};
use crate::data_models::ScopeType;
use crate::data_models::traits::ScopeRequest;

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub enum ResponseType {
    #[serde(rename = "code")]
    #[default]
    Code,
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct TokenInfoRequest {
    pub(crate) token: String,
    pub(crate) token_type: Option<TokenType>,
    pub(crate) client: Client,
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub struct AuthRequest {
    response_type: ResponseType,
    pub(crate) client: Client,
    scope: Option<String>,
    pkce: PKCE,
    pub state: Option<String>,
    pub nonce: Option<String>,
    response_mode: Option<String>,
    max_age: Option<u32>,
    id_token_hint: Option<String>,
    acr_values: Option<Vec<String>>,
}


impl AuthRequest {
    pub fn pkce(&self) -> PKCE {
        self.pkce.clone()
    }

    pub fn is_openid(&self) -> bool {
        match &self.scope {
            None => false,
            Some(scope) => scope.contains("openid"),
        }
    }
}

impl ScopeRequest for AuthRequest {
    fn scope(&self) -> HashSet<ScopeType> {
        let mut scopes = HashSet::new();
        if let Some(req_scope) = &self.scope {
            for sc in req_scope.split_ascii_whitespace() {
                if let Ok(scope_name) = ScopeType::from_str(sc) {
                    scopes.insert(scope_name);
                }
            }
        }
        scopes
    }
}


#[cfg(test)]
mod tests {
    use crate::data_models::ClaimName;
    use super::*;

    #[test]
    fn test_auth_request_pkce() {
        let pkce = PKCE {
            challenge: "some_challenge".to_string(),
            method: Default::default(),
        };
        let auth_req = AuthRequest {
            pkce: pkce.clone(),
            ..Default::default()
        };
        assert_eq!(auth_req.pkce(), pkce);
    }

    #[test]
    fn test_auth_request_is_openid() {
        let auth_req = AuthRequest {
            scope: Some("email occupation open_id".to_string()),
            ..Default::default()
        };
        assert!(auth_req.is_openid());
    }

    #[test]
    fn test_auth_request_is_not_openid() {
        let auth_req = AuthRequest {
            scope: Some("email occupation".to_string()),
            ..Default::default()
        };
        assert!(!auth_req.is_openid());
    }

    #[test]
    fn test_auth_request_scope() {
        let scopes = vec![ScopeType::Profile(ClaimName::Occupation),
                          ScopeType::Profile(ClaimName::Email), ScopeType::OpenId, ScopeType::Profile(ClaimName::DateOfBirth)];
        let auth_req = AuthRequest {
            scope: Some("occupation email open_id date_of_birth".to_string()),
            ..Default::default()
        };
        assert_eq!(auth_req.scope().difference(&scopes.into_iter().collect()).count(), 0);
    }

    #[test]
    fn test_deserialize_auth_request() {
        let req = r###"{
            "response_type": "code",
            "client": {
                "id": "27af2cbc-3138-4c44-9564-01e9c4259893",
                "secret": "temporary_secret",
                "redirect_uri": "https://example.com/auth/return"
            },
            "nonce": "sdjdusdwmjdklfvjhknfailfvd",
            "pkce": {
                "challenge": "some_hard_string",
                "method": "plain"
            },
            "scope": ["open_id","photo","title","name","surname","date_of_birth","email","occupation","company","phone"]
        }"###;
        let res = serde_json::from_str::<AuthRequest>(&req);
        assert!(res.is_ok());
    }
}