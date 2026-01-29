use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::{RelyingPartyUserBrief, SharedProfileWithOriginal};
use crate::data_models::scope::ScopeType;
use entity::shared_profile_claims;
use crate::errors::DatabaseError;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub enum ConsentStatus {
    #[default]
    Accepted,
    Denied,
    Revoked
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

#[derive(Clone, Debug,  PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AcceptedScope {
    pub scope_type_id: i32,
    pub scope_type: ScopeType,
    pub value: String,
}

impl TryFrom<&shared_profile_claims::ModelEx> for AcceptedScope {
    type Error = DatabaseError;

    fn try_from(value: &shared_profile_claims::ModelEx) -> Result<Self, Self::Error> {
        let claim_model = &value.claim.clone().into_option()
            .ok_or(DatabaseError::NotFound("claims for shared profile".to_string()))?;
        let scope_type: ScopeType = claim_model.name.clone().into();
        Ok(AcceptedScope {
                scope_type_id: value.claim_id.clone(),
                scope_type,
                value: value.value.clone(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Consent {
    pub rp_id: Uuid,
    pub profile_id: Option<Uuid>,
    pub scopes: Vec<AcceptedScope>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ConsentFull {
    pub id: Uuid,
    pub status: ConsentStatus,
    pub relying_party: RelyingPartyUserBrief,
    pub created_at: PrimitiveDateTime,
    pub expires_at: PrimitiveDateTime,
    pub shared_profile: Vec<SharedProfileWithOriginal>
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ConsentItem {
    pub id: Uuid,
    pub status: ConsentStatus,
    pub relying_party: RelyingPartyUserBrief,
    pub created_at: PrimitiveDateTime,
    pub expires_at: PrimitiveDateTime,
    pub shared_profile_id: Uuid,
    pub original_profile_id: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ExpireAfter {
    pub days: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SharedProfileUpdate {
    pub consent_id: Uuid,
    pub rp_key: String,
}




