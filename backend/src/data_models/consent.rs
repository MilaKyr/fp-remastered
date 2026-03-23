use crate::data_models::scope::ScopeType;
use crate::data_models::{AccessHistory, FlatSharedProfile, GdprConsentProfile, RelyingPartyUserBrief};
use crate::database::postgres::partial_models::SharedProfileClaimsPartialModel;
use serde::{Deserialize, Serialize};
use time::{Date};
use uuid::Uuid;

/**
Enum representing the consent status
*/
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ConsentStatus {
    #[default]
    Accepted,
    Denied,
    Revoked,
}

/**
Converts consent status reference from sea orm type to data models type
*/
impl From<&entity::sea_orm_active_enums::ConsentStatus> for ConsentStatus {
    fn from(value: &entity::sea_orm_active_enums::ConsentStatus) -> Self {
        match value {
            entity::sea_orm_active_enums::ConsentStatus::Accepted => ConsentStatus::Accepted,
            entity::sea_orm_active_enums::ConsentStatus::Denied => ConsentStatus::Denied,
            entity::sea_orm_active_enums::ConsentStatus::Revoked => ConsentStatus::Revoked,
        }
    }
}

/**
Converts consent status from sea orm type to data models type
*/
impl From<entity::sea_orm_active_enums::ConsentStatus> for ConsentStatus {
    fn from(value: entity::sea_orm_active_enums::ConsentStatus) -> Self {
        (&value).into()
    }
}

/**
Accepted scope information
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedScope {
    pub scope_type_id: i32,
    pub scope_type: ScopeType,
    pub value: String,
    pub original_value: String,
}

/**
Converts from database model to Accepted scope
*/
impl From<&SharedProfileClaimsPartialModel> for AcceptedScope {
    fn from(value: &SharedProfileClaimsPartialModel) -> Self {
        Self {
            scope_type_id: value.claim.id.clone(),
            scope_type: ScopeType::from(&value.claim.name),
            value: value.value.clone(),
            original_value: value.original_value.clone()
        }
    }
}

/**
Consent
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    pub rp_id: Uuid,
    pub key: String,
    pub profile_id: Uuid,
    pub scopes: Vec<AcceptedScope>,
}

/**
Full consent information, with expiration date, relying party description,
original values and access history
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentFull {
    pub id: Uuid,
    pub status: ConsentStatus,
    #[serde(rename(serialize = "rp"))]
    pub relying_party: RelyingPartyUserBrief,
    #[serde(rename(serialize = "createdAt"))]
    pub created_at: Date,
    #[serde(rename(serialize = "expiresAt"))]
    pub expires_at: Date,
    #[serde(rename(serialize = "originalProfile"))]
    pub original_profile: FlatSharedProfile,
    #[serde(rename(serialize = "accessHistory"))]
    pub access_history: Vec<AccessHistory>,
}

/**
GDPR consent information, does not include RP's ID
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GdprConsent {
    pub status: ConsentStatus,
    #[serde(rename(serialize = "rp"))]
    pub shared_with: String,
    #[serde(rename(serialize = "createdAt"))]
    pub created_at: Date,
    #[serde(rename(serialize = "expiresAt"))]
    pub expires_at: Date,
    #[serde(rename(serialize = "originalProfile"))]
    pub original_profile: GdprConsentProfile,
    #[serde(rename(serialize = "accessHistory"))]
    pub access_history: Vec<AccessHistory>,
}


/**
Converts from full consent to GDPR
*/
impl From<ConsentFull> for GdprConsent {
    fn from(value: ConsentFull) -> Self {
        Self {
            status: value.status,
            shared_with: value.relying_party.name.clone(),
            created_at: value.created_at.clone(),
            expires_at: value.expires_at.clone(),
            original_profile: GdprConsentProfile::from(value.original_profile.clone()),
            access_history: value.access_history.clone(),
        }
    }
}

/**
Consent item
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentItem {
    pub id: Uuid,
    pub status: ConsentStatus,
    #[serde(rename(serialize = "rp"))]
    pub relying_party: RelyingPartyUserBrief,
    #[serde(rename(serialize = "createdAt"))]
    pub created_at: Date,
    #[serde(rename(serialize = "expiresAt"))]
    pub expires_at: Date,
    #[serde(rename(serialize = "originalProfileId"))]
    pub original_profile_id: Uuid,
}

/**
Consent's new expiration date
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpireAfter {
    pub new_date: Date,
}


#[cfg(test)]
mod tests {
    use crate::data_models::{ClaimName, ClaimValue, FlatSharedProfileDetail};
    use crate::database::postgres::partial_models::ClaimPartialModel;
    use super::*;

    #[test]
    fn test_consent_full_to_gdpr_conversion() {
        let consent_id = Uuid::new_v4();
        let rp_id: Uuid = Uuid::new_v4();
        let consent_full = ConsentFull {
            id: consent_id,
            status: ConsentStatus::Accepted,
            relying_party: RelyingPartyUserBrief {
                id: rp_id,
                name: "name".to_string(),
                logo: "logo".to_string(),
            },
            created_at: Date::MIN,
            expires_at: Date::MAX,
            original_profile: FlatSharedProfile {
                title: Some(FlatSharedProfileDetail {
                    id: 1,
                    value: ClaimValue::String("title".to_string()),
                    optional: false,
                }),
                ..Default::default()
            },
            access_history: vec![],
        };
        let expected = GdprConsent {
            status: ConsentStatus::Accepted,
            shared_with: "name".to_string(),
            created_at: Date::MIN,
            expires_at: Date::MAX,
            original_profile: GdprConsentProfile {
                title: Some(ClaimValue::String("title".to_string())),
                ..Default::default()
            },
            access_history: vec![],
        };
        let result: GdprConsent = GdprConsent::from(consent_full.clone());
        assert_eq!(expected, result);
    }

    #[test]
    fn test_model_to_accepted_scope() {
        let model = SharedProfileClaimsPartialModel {
            claim: ClaimPartialModel { id: 0, name: entity::sea_orm_active_enums::ScopeType::ProfileName },
            value: "value".to_string(),
            original_value: "original_value".to_string(),
        };
        let expected = AcceptedScope {
            scope_type_id: 0,
            scope_type: ScopeType::Profile(ClaimName::Name),
            value: "value".to_string(),
            original_value: "original_value".to_string(),
        };
        let result = AcceptedScope::from(&model);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_consent_status_denied_conversion() {
        let consent = ConsentStatus::from(entity::sea_orm_active_enums::ConsentStatus::Denied);
        assert_eq!(ConsentStatus::Denied, consent);
    }

    #[test]
    fn test_consent_status_accepted_conversion() {
        let consent = ConsentStatus::from(entity::sea_orm_active_enums::ConsentStatus::Accepted);
        assert_eq!(ConsentStatus::Accepted, consent);
    }

    #[test]
    fn test_consent_status_revoked_conversion() {
        let consent = ConsentStatus::from(entity::sea_orm_active_enums::ConsentStatus::Revoked);
        assert_eq!(ConsentStatus::Revoked, consent);
    }
}