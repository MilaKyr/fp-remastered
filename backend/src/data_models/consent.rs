use crate::data_models::scope::ScopeType;
use crate::data_models::{AccessHistory, FlatSharedProfile, GdprConsentProfile, RelyingPartyUserBrief};
use crate::database::postgres::partial_models::SharedProfileClaimsPartialModel;
use crate::errors::{DatabaseError};
use entity::shared_profile_claims;
use serde::{Deserialize, Serialize};
use time::{Date};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub enum ConsentStatus {
    #[default]
    Accepted,
    Denied,
    Revoked,
}

impl From<&entity::sea_orm_active_enums::ConsentStatus> for ConsentStatus {
    fn from(value: &entity::sea_orm_active_enums::ConsentStatus) -> Self {
        match value {
            entity::sea_orm_active_enums::ConsentStatus::Accepted => ConsentStatus::Accepted,
            entity::sea_orm_active_enums::ConsentStatus::Denied => ConsentStatus::Denied,
            entity::sea_orm_active_enums::ConsentStatus::Revoked => ConsentStatus::Revoked,
        }
    }
}

impl From<entity::sea_orm_active_enums::ConsentStatus> for ConsentStatus {
    fn from(value: entity::sea_orm_active_enums::ConsentStatus) -> Self {
        (&value).into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AcceptedScope {
    pub scope_type_id: i32,
    pub scope_type: ScopeType,
    pub value: String,
    pub original_value: String,
}

impl From<&SharedProfileClaimsPartialModel> for AcceptedScope {
    fn from(value: &SharedProfileClaimsPartialModel) -> Self {
        Self {
            scope_type_id: value.claim.id.clone(),
            scope_type: value.claim.name.into(),
            value: value.value.clone(),
            original_value: value.original_value.clone()
        }
    }
}

impl TryFrom<&shared_profile_claims::ModelEx> for AcceptedScope {
    type Error = DatabaseError;

    fn try_from(value: &shared_profile_claims::ModelEx) -> Result<Self, Self::Error> {
        let claim_model = &value
            .claim
            .clone()
            .into_option()
            .ok_or(DatabaseError::NotFound(
                "claims for shared profile".to_string(),
            ))?;
        let scope_type: ScopeType = claim_model.name.clone().into();
        Ok(AcceptedScope {
            scope_type_id: value.claim_id.clone(),
            scope_type,
            value: value.value.clone(),
            original_value: value.original_value.clone(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Consent {
    pub rp_id: Uuid,
    pub key: String,
    pub profile_id: Uuid,
    pub scopes: Vec<AcceptedScope>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ExpireAfter {
    pub new_date: Date,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SharedProfileUpdate {
    pub consent_id: Uuid,
    pub rp_key: String,
}
