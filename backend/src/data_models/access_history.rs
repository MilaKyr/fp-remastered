use crate::data_models::relying_party::RelyingPartyUserBrief;
use crate::data_models::{ConsentStatus, SharedProfileBrief};
use serde::{Deserialize, Serialize};
use time::{Date, PrimitiveDateTime};
use utoipa::ToSchema;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AccessHistoryBrief {
    pub profile: SharedProfileBrief,
    pub relying_party: RelyingPartyUserBrief,
    pub consent_status: ConsentStatus,
    pub created_at: PrimitiveDateTime,
    pub expires_at: PrimitiveDateTime,
    pub last_access_date: Option<PrimitiveDateTime>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AccessHistory {
    pub date: Date,
    pub count: usize,
}
