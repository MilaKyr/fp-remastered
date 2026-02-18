use crate::data_models::scope::SsoClaims;
use crate::data_models::utils::unify_scopes;
use crate::data_models::{AcceptedScope, Client};
use crate::errors::{StateError, TokenError};
use entity::sea_orm_active_enums::IssuedTokenType;
use serde::{Deserialize, Serialize};
use std::env;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use time::ext::NumericalDuration;
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub struct TokenRequest {
    pub grant_type: GrantType,
    code: String,
    code_verifier: String, // PKCE
    refresh_token: Option<String>,
    #[serde(flatten)]
    pub client: Client,
    scope: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema, Default)]
pub enum GrantType {
    #[default]
    #[serde(alias = "authorization_code")]
    AuthorizationCode,
    #[serde(alias = "refresh_token")]
    RefreshToken,
}

impl FromStr for GrantType {
    type Err = TokenError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "authorization_code" => Ok(GrantType::AuthorizationCode),
            "refresh_token" => Ok(GrantType::RefreshToken),
            _ => Err(TokenError::UnsupportedGrantType),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Default, ToSchema)]
pub enum AuthTokenType {
    #[default]
    Bearer,
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Eq, PartialEq, Hash)]
pub enum TokenType {
    Access,
    Refresh,
    ID,
}

impl From<TokenType> for IssuedTokenType {
    fn from(value: TokenType) -> Self {
        match value {
            TokenType::Access => IssuedTokenType::Access,
            TokenType::Refresh => IssuedTokenType::Refresh,
            TokenType::ID => IssuedTokenType::ID,
        }
    }
}

impl Display for TokenType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::Access => write!(f, "access"),
            TokenType::Refresh => write!(f, "refresh"),
            TokenType::ID => write!(f, "id"),
        }
    }
}

impl From<IssuedTokenType> for TokenType {
    fn from(value: IssuedTokenType) -> Self {
        match value {
            IssuedTokenType::Access => TokenType::Access,
            IssuedTokenType::Refresh => TokenType::Refresh,
            IssuedTokenType::ID => TokenType::ID,
        }
    }
}

impl From<&IssuedTokenType> for TokenType {
    fn from(value: &IssuedTokenType) -> Self {
        match value {
            IssuedTokenType::Access => TokenType::Access,
            IssuedTokenType::Refresh => TokenType::Refresh,
            IssuedTokenType::ID => TokenType::ID,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct TokenResponse {
    access_token: String,
    token_type: AuthTokenType,
    expires_in: std::time::Duration,
    refresh_token: String,
    id_token: Option<String>,
    scope: String,
    key: String,
}

impl TokenResponse {
    pub(crate) fn new(
        access_token: String,
        refresh_token: String,
        scopes: Vec<AcceptedScope>,
        oidc_scopes: Vec<AcceptedScope>,
        id_token: Option<String>,
        key: String,
    ) -> Self {
        let final_scope: Vec<_> = unify_scopes(scopes, oidc_scopes);
        Self {
            access_token,
            token_type: AuthTokenType::Bearer,
            expires_in: std::time::Duration::new(3600, 0),
            refresh_token,
            id_token,
            scope: final_scope.join(" "),
            key,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
#[serde(untagged)]
pub enum IntrospectResponse {
    Active(ActiveIntrospectResponse),
    Inactive(InactiveIntrospectResponse),
}

impl IntrospectResponse {
    pub fn inactive() -> Self {
        Self::Inactive(InactiveIntrospectResponse { active: false })
    }
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct ActiveIntrospectResponse {
    pub active: bool,
    pub client_id: Uuid,
    pub token_type: TokenType,
    pub exp: PrimitiveDateTime,
    pub iat: PrimitiveDateTime,
    pub sub: String,
    pub aud: String,
    pub iss: String,
    pub jti: Uuid,
    pub scope: String,
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct InactiveIntrospectResponse {
    active: bool,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct IdToken {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    pub auth_time: i64,
    #[serde(flatten)]
    pub scopes: SsoClaims,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_hash: Option<String>,
}

impl IdToken {
    pub fn new_with_scope(scopes: &Vec<AcceptedScope>) -> Result<Self, StateError> {
        let expiration_sec: i64 = env::var("ID_TOKEN_EXPIRATION_SEC")?.parse()?;
        let now_odt = time::OffsetDateTime::now_utc();
        let expire_at = now_odt
            .checked_add(expiration_sec.seconds())
            .ok_or(StateError::TimestampError)?;
        let iss = env::var("ISS_NAME")?;
        let mut res = Self {
            iss,
            iat: now_odt.unix_timestamp(),
            exp: expire_at.unix_timestamp(),
            ..Default::default()
        };
        res.scopes = SsoClaims::new_with_scope(scopes);
        Ok(res)
    }
}
