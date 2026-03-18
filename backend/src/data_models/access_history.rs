use serde::{Deserialize, Serialize};
use time::{Date};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessHistory {
    pub date: Date,
    pub count: usize,
}
