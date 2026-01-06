use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use crate::data_models::{ConsentStatus, SharedProfileBrief, SharedProfileWithOriginal};
use crate::data_models::relying_party::RelyingPartyUserBrief;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AccessHistoryBrief {
    pub profile: SharedProfileBrief,
    pub relying_party: RelyingPartyUserBrief,
    pub consent_status: ConsentStatus,
    pub created_at: PrimitiveDateTime,
    pub expires_at: PrimitiveDateTime,
    pub last_access_date: Option<PrimitiveDateTime>
}


#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AccessHistory {
    pub profile: Vec<SharedProfileWithOriginal>,
    pub access_dates: Vec<PrimitiveDateTime>
}
