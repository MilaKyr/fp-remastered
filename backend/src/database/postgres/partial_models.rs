use entity::sea_orm_active_enums::{ConsentStatus, IssuedTokenType, OidcAuthMethod, ScopeType, VerificationStatus};
use sea_orm::prelude::{TimeDateTime};
use sea_orm::{DerivePartialModel};
use time::{Date, PrimitiveDateTime};
use uuid::Uuid;

/**
Client Keys
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::relying_party::Entity")]
pub struct ClientKeys {
    pub id: Uuid,
    pub public_key: String,
    pub secret: String,
    pub auth_method: OidcAuthMethod,
}

/**
Profile Claims
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::profile_claim::Entity")]
pub struct ProfileClaimsPartialModel {
    pub id: Uuid,
    #[sea_orm(nested)]
    pub claim: ClaimPartialModel,
    pub value: String,
}

/**
Shared profile claims in the consent
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::shared_profile_claims::Entity")]
pub struct SharedProfileClaimsPartialModel {
    #[sea_orm(nested)]
    pub claim: ClaimPartialModel,
    pub value: String,
    pub original_value: String,
}

/**
Scope
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::scope::Entity")]
pub struct ClaimPartialModel {
    pub id: i32,
    pub name: ScopeType,
}

/**
Relying party information
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::relying_party::Entity")]
pub struct RelyingPartyPartialModel {
    pub id: Uuid,
    pub name: String,
    pub logo: String,
    pub public_key: Option<String>,
}

/**
Consent status
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::consent_status::Entity")]
pub struct ConsentStatusPartialModel {
    pub name: ConsentStatus,
}

/**
Consent model
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::consent::Entity")]
pub struct ConsentPartialModel {
    pub id: Uuid,
    pub profile_id: Uuid,
    pub expire_at: Date,
    pub created_at: Date,
    #[sea_orm(nested)]
    pub status: ConsentStatusPartialModel,
    #[sea_orm(nested)]
    pub relying_party: RelyingPartyPartialModel,
}

/**
Token type
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::token_type::Entity")]
pub struct TokenModel {
    pub id: i32,
    pub name: IssuedTokenType,
}

/**
Brief information about consent
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::consent::Entity")]
pub struct TokenConsentInfo {
    pub id: Uuid,
    pub rp_id: Uuid,
    pub profile_id: Uuid,
}

/**
Token information
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::issued_token::Entity")]
pub struct TokenInfoModel {
    pub id: Uuid,
    #[sea_orm(nested)]
    pub token: TokenModel,
    pub expire_at: TimeDateTime,
    pub created_at: TimeDateTime,
    #[sea_orm(nested)]
    pub consent: TokenConsentInfo,
}

/**
Auth model
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::auth::Entity")]
pub struct Auth {
    pub email: String,
    pub last_authenticated: PrimitiveDateTime,
}

/**
OTP
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::user_setting::Entity")]
pub struct UserSettingOtp {
    pub otp_enabled: bool,
    pub otp_verified: bool,
}

/**
Users model
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::users::Entity")]
pub struct UserPartialModel {
    pub id: Uuid,
    pub username: Option<String>,
    pub name: Option<String>,
    pub photo: Option<String>,
    #[sea_orm(nested)]
    pub auth: Auth,
    #[sea_orm(nested)]
    pub user_settings: UserSettingOtp,
}

/**
Verification status
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::verification_status::Entity")]
pub struct VerificationStatusPartial {
    pub name: VerificationStatus,
}

/**
Client credentials
*/
#[derive(Debug, DerivePartialModel, PartialEq)]
#[sea_orm(entity = "entity::relying_party::Entity")]
pub struct ClientCredentials {
    #[sea_orm(nested)]
    pub verification_status: VerificationStatusPartial,
    pub contact_email: String,
    pub secret: Option<String>,
    pub auth_method: OidcAuthMethod,
    pub public_key: Option<String>,
}
