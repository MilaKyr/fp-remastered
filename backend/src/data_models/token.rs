use crate::data_models::scope::SsoClaims;
use crate::data_models::utils::unify_scopes;
use crate::data_models::{AcceptedScope, Client};
use crate::errors::{StateError, TokenError};
use entity::sea_orm_active_enums::IssuedTokenType;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use time::ext::NumericalDuration;
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use crate::configuration::SsoSettings;

/**
Token request
*/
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

/**
Enum defining the grant types
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema, Default)]
pub enum GrantType {
    #[default]
    #[serde(alias = "authorization_code")]
    AuthorizationCode,
    #[serde(alias = "refresh_token")]
    RefreshToken,
}

/**
Converts string to GrantType.
If fails, return TokenError
*/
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

/**
Authorisation token type.
Only Bearer is supported according to
https://openid.net/specs/openid-connect-core-1_0.html#TokenResponse
*/
#[derive(Serialize, Deserialize, Debug, Default, ToSchema, PartialEq, Eq)]
pub enum AuthTokenType {
    #[default]
    Bearer,
}

/**
Available token types
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Hash)]
pub enum TokenType {
    Access,
    Refresh,
    ID,
}

/**
Converts sea-orm token type to data models token type
*/
impl From<TokenType> for IssuedTokenType {
    fn from(value: TokenType) -> Self {
        match value {
            TokenType::Access => IssuedTokenType::Access,
            TokenType::Refresh => IssuedTokenType::Refresh,
            TokenType::ID => IssuedTokenType::ID,
        }
    }
}

/**
Converts token type to string
*/
impl Display for TokenType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::Access => write!(f, "access"),
            TokenType::Refresh => write!(f, "refresh"),
            TokenType::ID => write!(f, "id"),
        }
    }
}

/**
Converts from sea-orm token type to token type
*/
impl From<IssuedTokenType> for TokenType {
    fn from(value: IssuedTokenType) -> Self {
        TokenType::from(&value)
    }
}

/**
Converts from sea-orm token type as reference to token type
*/
impl From<&IssuedTokenType> for TokenType {
    fn from(value: &IssuedTokenType) -> Self {
        match value {
            IssuedTokenType::Access => TokenType::Access,
            IssuedTokenType::Refresh => TokenType::Refresh,
            IssuedTokenType::ID => TokenType::ID,
        }
    }
}

/**
Token response
according to RFC6749.
https://datatracker.ietf.org/doc/html/rfc6749#section-5
*/
#[derive(Serialize, Deserialize, Debug, ToSchema, PartialEq, Eq)]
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
    /// creates new token response
    /// * `access_token`
    /// * `refresh_token`
    /// * `scopes` - vector of accepted scopes
    /// * `oidc_scopes` - vector of accepted scopes for ID token
    /// * `id_token` - optional
    /// * `key` - encrypted symmetric key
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

/**
Introspect response
according to RFC7662
https://datatracker.ietf.org/doc/html/rfc7662#section-2.2
*/
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(untagged)]
pub enum IntrospectResponse {
    Active(ActiveIntrospectResponse),
    Inactive(InactiveIntrospectResponse),
}

impl IntrospectResponse {
    /// creates inactive response
    pub fn inactive() -> Self {
        Self::Inactive(InactiveIntrospectResponse { active: false })
    }
}

/**
Active token response
*/
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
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

/**
Inactive token response
*/
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct InactiveIntrospectResponse {
    active: bool,
}

/**
ID token according to OIDC
https://openid.net/specs/openid-connect-core-1_0.html#IDToken
*/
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
    
    /// creates new IdToken
    /// * `scopes` - iterator over accepted scope
    /// * `sso_config` - SSO settings file
    pub fn new_with_scope(scopes: &[AcceptedScope], sso_config: &SsoSettings) -> Result<Self, StateError> {
        let now_odt = time::OffsetDateTime::now_utc();
        let expire_at = now_odt
            .checked_add(sso_config.id_token_expiration_sec.seconds())
            .ok_or(StateError::TimestampError)?;
        let mut res = Self {
            iss: sso_config.iss.clone(),
            iat: now_odt.unix_timestamp(),
            exp: expire_at.unix_timestamp(),
            ..Default::default()
        };
        res.scopes = SsoClaims::new_with_scope(scopes);
        Ok(res)
    }
}

#[cfg(test)]
mod tests {
    use crate::data_models::{ClaimName, ScopeType};
    use super::*;

    #[test]
    fn test_id_token() {
        let sso_settings = SsoSettings {
            iss: "ISS_NAME".to_string(),
            frontend_url: "frontend".to_string(),
            backend_url: "backend".to_string(),
            id_token_expiration_sec: 300, };
        let now_odt = time::OffsetDateTime::now_utc();
        let expiration_time = now_odt
            .checked_add(15.seconds())
            .unwrap();
        let id_token = IdToken {
            iss: "ISS_NAME".to_string(),
            aud: "".to_string(),
            sub: "".to_string(),
            exp: now_odt.unix_timestamp(),
            iat: expiration_time.unix_timestamp(),
            nonce: None,
            auth_time: 0,
            scopes: Default::default(),
            at_hash: None,
        };
        let result = IdToken::new_with_scope(&vec![], &sso_settings);
        assert!(result.is_ok());
        let unwrapped = result.unwrap();
        assert_eq!(unwrapped.iss, id_token.iss);
        assert_eq!(unwrapped.aud, id_token.aud);
        assert_eq!(unwrapped.sub, id_token.sub);
        assert!(unwrapped.nonce.is_none());
        assert_eq!(unwrapped.auth_time, id_token.auth_time);
        assert_eq!(unwrapped.scopes, id_token.scopes);
        assert_eq!(unwrapped.at_hash, id_token.at_hash);
    }

    #[test]
    fn test_inactive() {
        let expected = IntrospectResponse::Inactive(InactiveIntrospectResponse {
            active: false,
        });
        assert_eq!(IntrospectResponse::inactive(), expected);
    }

    #[test]
    fn test_token_response() {
        let expected = TokenResponse {
            access_token: "access".to_string(),
            token_type: Default::default(),
            expires_in: std::time::Duration::from_secs(3600),
            refresh_token: "refresh".to_string(),
            id_token: Some("id_token".to_string()),
            scope: "email name surname".to_string(),
            key: "key".to_string(),
        };
        let result = TokenResponse::new(
            "access".to_string(), "refresh".to_string(),
            vec![AcceptedScope {
                scope_type_id: 0,
                scope_type: ScopeType::Profile(ClaimName::Email),
                value: "email".to_string(),
                original_value: "original_email".to_string(),
            },
                 AcceptedScope {
                     scope_type_id: 0,
                     scope_type: ScopeType::Profile(ClaimName::Name),
                     value: "name".to_string(),
                     original_value: "original_name".to_string(),
                 }],
            vec![AcceptedScope {
                scope_type_id: 0,
                scope_type: ScopeType::Profile(ClaimName::Surname),
                value: "surname".to_string(),
                original_value: "original_surname".to_string(),
            }],
            Some("id_token".to_string()), "key".to_string()
        );
        assert_eq!(expected.token_type, result.token_type);
        assert_eq!(expected.access_token, result.access_token);
        assert_eq!(expected.refresh_token, result.refresh_token);
        assert_eq!(expected.id_token, result.id_token);
        assert_eq!(expected.key, result.key);
        assert_eq!(expected.expires_in, result.expires_in);
        assert!(expected.scope.contains("email"));
        assert!(expected.scope.contains("name"));
        assert!(expected.scope.contains("surname"));
    }

    #[test]
    fn test_access_token_type_conversion() {
        let token_type = TokenType::from(IssuedTokenType::Access);
        assert_eq!(token_type, TokenType::Access);
        let token_type = TokenType::from(&IssuedTokenType::Access);
        assert_eq!(token_type, TokenType::Access);
    }

    #[test]
    fn test_refresh_token_type_conversion() {
        let token_type = TokenType::from(IssuedTokenType::Refresh);
        assert_eq!(token_type, TokenType::Refresh);
        let token_type = TokenType::from(&IssuedTokenType::Refresh);
        assert_eq!(token_type, TokenType::Refresh);
    }

    #[test]
    fn test_id_token_type_conversion() {
        let token_type = TokenType::from(IssuedTokenType::ID);
        assert_eq!(token_type, TokenType::ID);
        let token_type = TokenType::from(&IssuedTokenType::ID);
        assert_eq!(token_type, TokenType::ID);
    }

    #[test]
    fn test_token_type_to_str() {
        assert_eq!(TokenType::ID.to_string(), "id".to_string());
        assert_eq!(TokenType::Refresh.to_string(), "refresh".to_string());
        assert_eq!(TokenType::Access.to_string(), "access".to_string());
    }

    #[test]
    fn test_grant_type_from_str() {
        assert_eq!(GrantType::from_str("refresh_token").unwrap(), GrantType::RefreshToken);
        assert_eq!(GrantType::from_str("authorization_code").unwrap(), GrantType::AuthorizationCode);
        assert!(GrantType::from_str("id_token").is_err());
    }

    #[test]
    fn test_issued_token_to_token_type() {
        assert_eq!(TokenType::from(IssuedTokenType::Access), TokenType::Access);
        assert_eq!(TokenType::from(IssuedTokenType::Refresh), TokenType::Refresh);
        assert_eq!(TokenType::from(IssuedTokenType::ID), TokenType::ID);
    }

    #[test]
    fn test_token_type_to_issued_token() {
        assert_eq!(IssuedTokenType::from(TokenType::Access), IssuedTokenType::Access);
        assert_eq!(IssuedTokenType::from(TokenType::Refresh), IssuedTokenType::Refresh);
        assert_eq!(IssuedTokenType::from(TokenType::ID), IssuedTokenType::ID);
    }
}
