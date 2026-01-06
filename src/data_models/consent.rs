use std::str::FromStr;
use serde::{Serialize, Deserialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::{RelyingPartyUserBrief, SharedProfileWithOriginal};
use crate::data_models::scope::ScopeName;
use crate::entity::shared_profile_claims;
use crate::errors::DatabaseError;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub enum ConsentStatus {
    #[default]
    Accepted,
    Denied,
    Revoked
}

impl From<crate::entity::sea_orm_active_enums::ConsentStatus> for ConsentStatus {
    fn from(value: crate::entity::sea_orm_active_enums::ConsentStatus) -> Self {
        match value {
            crate::entity::sea_orm_active_enums::ConsentStatus::Accepted => ConsentStatus::Accepted,
            crate::entity::sea_orm_active_enums::ConsentStatus::Denied => ConsentStatus::Denied,
            crate::entity::sea_orm_active_enums::ConsentStatus::Revoked => ConsentStatus::Revoked,
        }
    }
}

impl From<&crate::entity::sea_orm_active_enums::ConsentStatus> for ConsentStatus {
    fn from(value: &crate::entity::sea_orm_active_enums::ConsentStatus) -> Self {
        match value {
            crate::entity::sea_orm_active_enums::ConsentStatus::Accepted => ConsentStatus::Accepted,
            crate::entity::sea_orm_active_enums::ConsentStatus::Denied => ConsentStatus::Denied,
            crate::entity::sea_orm_active_enums::ConsentStatus::Revoked => ConsentStatus::Revoked,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct AcceptedScope {
    pub id: i32,
    pub name: ScopeName,
    pub value: String,
}

impl TryFrom<&shared_profile_claims::ModelEx> for AcceptedScope {
    type Error = DatabaseError;

    fn try_from(value: &shared_profile_claims::ModelEx) -> Result<Self, Self::Error> {
        let claim_model = &value.claim.clone().into_option()
            .ok_or(DatabaseError::NotFound("claims for shared profile".to_string()))?;
        let scope_name = ScopeName::from_str(&claim_model.name)
            .map_err(|_| DatabaseError::NotFound("Claim name".to_string()))?;
        Ok(AcceptedScope {
                id: value.claim_id.clone(),
                name: scope_name,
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
pub struct ExpireAfter {
    pub days: u32,
}




