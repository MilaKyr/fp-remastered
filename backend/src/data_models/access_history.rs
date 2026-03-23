use serde::{Deserialize, Serialize};
use time::{Date};

/**
Access history.
Contains date and count of data requests on this date
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessHistory {
    pub date: Date,
    pub count: usize,
}
