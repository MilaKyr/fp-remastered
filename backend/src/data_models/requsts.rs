use crate::data_models::pkce::{PKCEMethod, PKCE};
use crate::data_models::utils::transform_scopes;
use crate::data_models::ScopeType;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;
use crate::errors::{SSOError};

/**
Response type.
Only code is implemented
*/
#[derive(Serialize, Deserialize, Debug, ToSchema, Default, PartialEq, Eq)]
pub enum ResponseType {
    #[serde(alias = "code")]
    #[default]
    #[schema(rename="code")]
    Code,
}

/**
Converts response type from string.
If fails, SSOError returned
*/
impl FromStr for ResponseType {
    type Err = SSOError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "code" => Ok(ResponseType::Code),
            _ => Err(SSOError::UnsupportedResponseType),
        }
    }
}

/**
Converts response type to string
*/
impl Display for ResponseType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ResponseType::Code => write!(f, "code"),
        }
    }
}

/**
Response mode.
Only `query` and `fragment` available
*/
#[derive(Serialize, Deserialize, ToSchema, Debug, Default, PartialEq, Eq)]
#[serde(untagged)]
pub enum ResponseMode {
    #[default]
    #[serde(alias = "query")]
    Query,
    #[serde(alias = "fragment")]
    Fragment,
}

/**
Converts response mode to string
*/
impl Display for ResponseMode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ResponseMode::Query => write!(f, "query"),
            ResponseMode::Fragment => write!(f, "fragment"),
        }
    }
}

/**
Decodes response mode from string.
If string is unknown, defaults to `query`
*/
impl FromStr for ResponseMode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let response_mode = match s {
            "query" => ResponseMode::Query,
            "fragment" => ResponseMode::Fragment,
            _ => ResponseMode::Query,
        };
        Ok(response_mode)
    }
}

/**
Display type.
Only `Page`variant is supported
*/
#[derive(Serialize, Deserialize, Debug, ToSchema, Default, PartialEq, Eq)]
pub enum DisplayType {
    #[serde(alias = "page")]
    #[default]
    Page,
    #[serde(alias = "popup")]
    Popup,
    #[serde(alias = "touch")]
    Touch,
    #[serde(alias = "wap")]
    Wap,
}

/**
Prompt Type.
Does not support `select_account`
*/
#[derive(Serialize, Deserialize, Debug, Copy, Clone, ToSchema, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum PromptType {
    #[serde(alias = "none")]
    None,
    #[serde(alias = "login")]
    Login,
    #[serde(alias = "consent")]
    Consent,
    #[serde(alias = "unknown")]
    Unknown,
}

/**
Converts string to PromptType.
If string is unknown, returns Unknown prompt type.
Should not fail according to OIDC
https://openid.net/specs/openid-connect-core-1_0.html#AuthRequest
*/
impl FromStr for PromptType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "none" => Ok(PromptType::None),
            "login" => Ok(PromptType::Login),
            "consent" => Ok(PromptType::Consent),
            _ => Ok(PromptType::Unknown),
        }
    }
}


/**
Authorise request parameters used in internal requests
*/
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq)]
pub struct AuthGetRequest {
    pub response_type: ResponseType,
    pub client_id: Uuid,
    pub redirect_uri: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub id_scope: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub scope: Option<String>,
    #[serde(flatten)]
    pub pkce: PKCE,
    pub state: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub nonce: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub max_age: Option<u64>,
    pub display: Option<DisplayType>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub prompt: Option<Vec<PromptType>>,
    pub response_mode: Option<ResponseMode>,
}

/**
Converts hashmap of strings to AuthGetRequest
*/
impl From<&HashMap<String, String>> for AuthGetRequest {
    fn from(value: &HashMap<String, String>) -> Self {
        let max_age = value.get("max_age").and_then(|v| v.parse::<u64>().ok());
        let display = value
            .get("display")
            .and_then(|v| serde_json::from_str::<DisplayType>(v).ok());
        let prompt = value.get("prompt").and_then(|v| {
            let mut res = vec![];
            for prom in v.split_ascii_whitespace() {
                if let Some(prompt_type) = PromptType::from_str(&prom).ok() {
                    res.push(prompt_type);
                }
            }
            Some(res)
        });
        let response_mode = value
            .get("response_mode")
            .and_then(|v| serde_json::from_str::<ResponseMode>(v).ok());
        let response_type = value
            .get("response_type")
            .and_then(|v| serde_json::from_str::<ResponseType>(v).ok())
            .unwrap_or(ResponseType::Code);

        Self {
            response_type,
            client_id: Uuid::from_str(value.get("client_id").unwrap()).unwrap(),
            redirect_uri: value.get("redirect_uri").cloned().unwrap(),
            id_scope: value.get("id_scope").cloned(),
            scope: value.get("scope").cloned(),
            pkce: PKCE {
                code_challenge: value.get("code_challenge").cloned().unwrap(),
                code_challenge_method: PKCEMethod::S256,
            },
            state: value.get("state").cloned().unwrap(),
            nonce: value.get("nonce").cloned(),
            response_mode,
            max_age,
            display,
            prompt,
        }
    }
}

impl AuthGetRequest {

    /// indicates if OIDC scope is requested
    pub fn is_openid(&self) -> bool {
        match &self.scope {
            None => false,
            Some(scope) => scope.contains("openid"),
        }
    }

    /// returns hashset of scopes associated with OIDC
    pub fn oidc_scope(&self) -> HashSet<ScopeType> {
        transform_scopes(&self.id_scope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_type_from_string() {
        assert_eq!(PromptType::from_str("none").unwrap(), PromptType::None);
        assert_eq!(PromptType::from_str("login").unwrap(), PromptType::Login);
        assert_eq!(PromptType::from_str("consent").unwrap(), PromptType::Consent);
        assert_eq!(PromptType::from_str("abc").unwrap(), PromptType::Unknown);
    }

    #[test]
    fn test_response_mode_from_string() {
        assert_eq!(ResponseMode::from_str("fragment"), Ok(ResponseMode::Fragment));
        assert_eq!(ResponseMode::from_str("query"), Ok(ResponseMode::Query));
        assert_eq!(ResponseMode::from_str("form_post"), Ok(ResponseMode::Query));

        assert_eq!(ResponseMode::Fragment.to_string(), "fragment".to_string());
        assert_eq!(ResponseMode::Query.to_string(), "query".to_string());
    }

    #[test]
    fn test_response_type_to_string() {
        assert_eq!(ResponseType::Code.to_string(), "code".to_string());
        assert_eq!(ResponseType::from_str("code").unwrap(), ResponseType::Code);
        assert!(ResponseType::from_str("id_token").is_err());
    }

    #[test]
    fn test_auth_get_req_from_hashmap() {
        let client_id = Uuid::new_v4();
        let hm: HashMap<String, String> = vec![
            ("response_type", "code"),
            ("client_id", &client_id.to_string()),
            ("redirect_uri", "https://example.com"),
            ("id_scope", "name surname"),
            ("scope", "openid name surname"),
            ("code_challenge", "abc"),
            ("code_challenge_method", "S256"),
            ("state", "state"),
            ("nonce", "nonce"),
            ("prompt", "none"),
        ].into_iter().map(|pair| (pair.0.to_string(), pair.1.to_string())).collect();
        let expected = AuthGetRequest {
            response_type: ResponseType::Code,
            client_id,
            redirect_uri: "https://example.com".to_string(),
            id_scope: Some("name surname".to_string()),
            scope: Some("openid name surname".to_string()),
            pkce: PKCE {
                code_challenge: "abc".to_string(),
                code_challenge_method: PKCEMethod::S256,
            },
            state: "state".to_string(),
            nonce: Some("nonce".to_string()),
            prompt: Some(vec![PromptType::None]),
            ..Default::default()
        };
        let result = AuthGetRequest::from(&hm);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_is_open_id() {
        let mut req = AuthGetRequest::default();
        req.scope = Some("openid, name".to_string());
        assert!(req.is_openid());
    }

    #[test]
    fn test_is_open_id_empty() {
        let req = AuthGetRequest::default();
        assert!(!req.is_openid());
    }

    #[test]
    fn test_is_not_open_id() {
        let mut req = AuthGetRequest::default();
        req.scope = Some("name".to_string());
        assert!(!req.is_openid());
    }

    #[test]
    fn test_oidc_scope() {
        let mut req = AuthGetRequest::default();
        req.id_scope = Some("name".to_string());
        assert!(!req.oidc_scope().is_empty());
    }
}
