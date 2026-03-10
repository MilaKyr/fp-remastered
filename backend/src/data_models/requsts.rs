use crate::data_models::pkce::{PKCEMethod, PKCE};
use crate::data_models::utils::transform_scopes;
use crate::data_models::ScopeType;
use crate::data_models::{Client, TokenType};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;
use crate::errors::{RequestError, SSOError, TokenError};

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub enum ResponseType {
    #[serde(alias = "code")]
    #[default]
    Code,
}

impl FromStr for ResponseType {
    type Err = SSOError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "code" => Ok(ResponseType::Code),
            _ => Err(SSOError::UnsupportedResponseType),
        }
    }
}

impl Display for ResponseType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ResponseType::Code => write!(f, "code"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Default, PartialEq, Eq)]
#[serde(untagged)]
pub enum ResponseMode {
    #[default]
    #[serde(alias = "query")]
    Query,
    #[serde(alias = "fragment")]
    Fragment,
}
impl Display for ResponseMode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ResponseMode::Query => write!(f, "query"),
            ResponseMode::Fragment => write!(f, "fragment"),
        }
    }
}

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

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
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

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct TokenInfoRequest {
    pub(crate) token: String,
    pub(crate) token_type: Option<TokenType>,
    pub(crate) client: Option<Client>,
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub struct AuthRequest {
    response_type: ResponseType,
    #[serde(flatten)]
    pub(crate) client: Option<Client>,
    id_scope: Option<String>,
    scope: Option<String>,
    #[serde(flatten)]
    pkce: PKCE,
    pub state: Option<String>,
    pub nonce: Option<String>,
    pub max_age: Option<u64>,
    pub display: Option<DisplayType>,
    pub prompt: Option<Vec<PromptType>>,
    id_token_hint: Option<String>,
    acr_values: Option<Vec<String>>,
    pub client_assertion_type: Option<String>,
    pub client_assertion: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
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

impl From<&HashMap<String, String>> for AuthGetRequest {
    fn from(value: &HashMap<String, String>) -> Self {
        let max_age = value.get("max_age").and_then(|v| v.parse::<u64>().ok());
        let display = value
            .get("display")
            .and_then(|v| serde_json::from_str::<DisplayType>(v).ok());
        let prompt = value.get("prompt").and_then(|v| {
            let mut res = vec![];
            for prom in v.split_ascii_whitespace() {
                if let Some(prompt_type) = serde_json::from_str::<PromptType>(&prom).ok() {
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
    pub fn pkce(&self) -> PKCE {
        self.pkce.clone()
    }

    pub fn is_openid(&self) -> bool {
        match &self.scope {
            None => false,
            Some(scope) => scope.contains("openid"),
        }
    }

    pub fn oidc_scope(&self) -> HashSet<ScopeType> {
        transform_scopes(&self.id_scope)
    }
}
