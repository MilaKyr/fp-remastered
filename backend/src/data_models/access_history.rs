use serde::{Deserialize, Serialize};
use time::{Date};
use utoipa::ToSchema;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct AccessHistory {
    pub date: Date,
    pub count: usize,
}
