use std::collections::HashSet;
use std::env;
use std::fmt::{Display, Formatter};
use serde::{Deserialize, Serialize};
use time::ext::NumericalDuration;
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Client};
use crate::data_models::scope::{ScopeType, SsoClaims};
use crate::data_models::utils::{transform_scopes, unify_scopes};
use entity::sea_orm_active_enums::IssuedTokenType;
use crate::errors::{SSOError, StateError};

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub struct TokenRequest {
    pub grant_type: GrantType,
    code: String,
    code_verifier: String, // PKCE
    refresh_token: Option<String>,
    pub client: Client,
    scope: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema, Default)]
pub enum GrantType {
    #[default]
    #[serde(alias = "authorization_code")]
    AuthorizationCode,
    #[serde(alias = "refresh_token")]
    RefreshToken
}


impl TokenRequest {
    pub fn code_verifier(&self) -> &String {
        &self.code_verifier
    }

    pub fn code(&self) -> &String {
        &self.code
    }

    pub fn refresh_token(&self) -> Result<String, SSOError> {
        if self.grant_type == GrantType::RefreshToken {
            return Ok(self.refresh_token.clone().unwrap())
        }
        Err(SSOError::UnsupportedGrantType)
    }

    pub fn scope(&self) -> HashSet<ScopeType> {
        transform_scopes(&self.scope)
    }
}


// sub 	string 	Subject - Identifier for the End-User at the Issuer.
// name 	string 	End-User's full name in displayable form including all name parts, possibly including titles and suffixes, ordered according to the End-User's locale and preferences.
// given_name 	string 	Given name(s) or first name(s) of the End-User. Note that in some cultures, people can have multiple given names; all can be present, with the names being separated by space characters.
// family_name 	string 	Surname(s) or last name(s) of the End-User. Note that in some cultures, people can have multiple family names or no family name; all can be present, with the names being separated by space characters.
// middle_name 	string 	Middle name(s) of the End-User. Note that in some cultures, people can have multiple middle names; all can be present, with the names being separated by space characters. Also note that in some cultures, middle names are not used.
// nickname 	string 	Casual name of the End-User that may or may not be the same as the given_name. For instance, a nickname value of Mike might be returned alongside a given_name value of Michael.
// preferred_username 	string 	Shorthand name by which the End-User wishes to be referred to at the RP, such as janedoe or j.doe. This value MAY be any valid JSON string including special characters such as @, /, or whitespace. The RP MUST NOT rely upon this value being unique, as discussed in Section 5.7.
// profile 	string 	URL of the End-User's profile page. The contents of this Web page SHOULD be about the End-User.
// picture 	string 	URL of the End-User's profile picture. This URL MUST refer to an image file (for example, a PNG, JPEG, or GIF image file), rather than to a Web page containing an image. Note that this URL SHOULD specifically reference a profile photo of the End-User suitable for displaying when describing the End-User, rather than an arbitrary photo taken by the End-User.
// website 	string 	URL of the End-User's Web page or blog. This Web page SHOULD contain information published by the End-User or an organization that the End-User is affiliated with.
// email 	string 	End-User's preferred e-mail address. Its value MUST conform to the RFC 5322 [RFC5322] addr-spec syntax. The RP MUST NOT rely upon this value being unique, as discussed in Section 5.7.
// email_verified 	boolean 	True if the End-User's e-mail address has been verified; otherwise false. When this Claim Value is true, this means that the OP took affirmative steps to ensure that this e-mail address was controlled by the End-User at the time the verification was performed. The means by which an e-mail address is verified is context specific, and dependent upon the trust framework or contractual agreements within which the parties are operating.
// gender 	string 	End-User's gender. Values defined by this specification are female and male. Other values MAY be used when neither of the defined values are applicable.
// birthdate 	string 	End-User's birthday, represented as an ISO 8601-1 [ISO8601‑1] YYYY-MM-DD format. The year MAY be 0000, indicating that it is omitted. To represent only the year, YYYY format is allowed. Note that depending on the underlying platform's date related function, providing just year can result in varying month and day, so the implementers need to take this factor into account to correctly process the dates.
// zoneinfo 	string 	String from IANA Time Zone Database [IANA.time‑zones] representing the End-User's time zone. For example, Europe/Paris or America/Los_Angeles.
// locale 	string 	End-User's locale, represented as a BCP47 [RFC5646] language tag. This is typically an ISO 639 Alpha-2 [ISO639] language code in lowercase and an ISO 3166-1 Alpha-2 [ISO3166‑1] country code in uppercase, separated by a dash. For example, en-US or fr-CA. As a compatibility note, some implementations have used an underscore as the separator rather than a dash, for example, en_US; Relying Parties MAY choose to accept this locale syntax as well.
// phone_number 	string 	End-User's preferred telephone number. E.164 [E.164] is RECOMMENDED as the format of this Claim, for example, +1 (425) 555-1212 or +56 (2) 687 2400. If the phone number contains an extension, it is RECOMMENDED that the extension be represented using the RFC 3966 [RFC3966] extension syntax, for example, +1 (604) 555-1234;ext=5678.
// phone_number_verified 	boolean 	True if the End-User's phone number has been verified; otherwise false. When this Claim Value is true, this means that the OP took affirmative steps to ensure that this phone number was controlled by the End-User at the time the verification was performed. The means by which a phone number is verified is context specific, and dependent upon the trust framework or contractual agreements within which the parties are operating. When true, the phone_number Claim MUST be in E.164 format and any extensions MUST be represented in RFC 3966 format.
// address 	JSON object 	End-User's preferred postal address. The value of the address member is a JSON [RFC8259] structure containing some or all of the members defined in Section 5.1.1.
// updated_at 	number 	Time the End-User's information was last updated. Its value is a JSON number representing the number of seconds from 1970-01-01T00:00:00Z as measured in UTC until the date/time.

#[derive(Serialize, Deserialize, Debug, Default, ToSchema)]
pub enum AuthTokenType {
    #[default]
    Bearer,
    MAC
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Eq, PartialEq, Hash)]
pub enum TokenType {
    Access,
    Refresh,
    ID
}


impl From<TokenType> for entity::sea_orm_active_enums::IssuedTokenType {
    fn from(value: TokenType) -> Self {
        match value {
            TokenType::Access => entity::sea_orm_active_enums::IssuedTokenType::Access,
            TokenType::Refresh => entity::sea_orm_active_enums::IssuedTokenType::Refresh,
            TokenType::ID => entity::sea_orm_active_enums::IssuedTokenType::ID,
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
    scope: String
}


impl TokenResponse {
    pub(crate) fn new(access_token: String,
                      refresh_token: String,
                      scopes: Vec<AcceptedScope>,
                      oidc_scopes: Vec<AcceptedScope>,
                      id_token: Option<String>) -> Self {
        let final_scope: Vec<_> = unify_scopes(scopes, oidc_scopes);
        Self {
            access_token,
            token_type: AuthTokenType::Bearer,
            expires_in: std::time::Duration::new(3600, 0),
            refresh_token,
            id_token,
            scope: final_scope.join(" ")
        }
    }
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
#[serde(untagged)]
pub enum IntrospectResponse {
    Active(ActiveIntrospectResponse),
    Inactive(InactiveIntrospectResponse)
}

impl IntrospectResponse {
    pub fn inactive() -> Self {
        Self::Inactive(InactiveIntrospectResponse{active: false})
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
    pub nonce: Option<String>,
    pub auth_time: i64,
    #[serde(flatten)]
    pub scopes: SsoClaims,
}

impl IdToken {
    pub fn new_with_scope(scopes: &Vec<AcceptedScope>) -> Result<Self, StateError> {
        let expiration_sec: i64 = env::var("ID_TOKEN_EXPIRATION_SEC")?.parse()?;
        let now_odt = time::OffsetDateTime::now_utc();
        let expire_at = now_odt.checked_add(expiration_sec.seconds())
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

#[cfg(test)]
mod tests {
    use crate::data_models::ClaimName;
    use super::*;

    #[test]
    fn test_token_response() {
        let scopes: Vec<AcceptedScope> = vec![AcceptedScope {
            scope_type: ScopeType::Profile(ClaimName::Address),
            ..Default::default()
        },
            AcceptedScope {
            scope_type: ScopeType::Profile(ClaimName::Company),
            ..Default::default()
        },
            AcceptedScope {
            scope_type: ScopeType::Profile(ClaimName::Name),
            ..Default::default()
        }];
        let resp = TokenResponse::new("access_token_test".to_string(),
        "refresh_token".to_string(), scopes, vec![], None);
        assert_eq!(resp.scope, "address,company,name".to_string());
    }

    #[test]
    fn test_token_req_code_verifier() {
        let code_verifier = "code_verifier".to_string();
        let request = TokenRequest {
            code: "code".to_string(),
            code_verifier: code_verifier.clone(),
            ..Default::default()
        };
        assert_eq!(request.code_verifier(), &code_verifier);
    }

    #[test]
    fn test_token_req_code() {
        let code = "code".to_string();
        let request = TokenRequest {
            code: code.clone(),
            code_verifier: "code_verifier".to_string(),
            ..Default::default()
        };
        assert_eq!(request.code(), &code);
    }
}
