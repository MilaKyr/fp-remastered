use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug)]
pub struct Otp {
    secret: String,
    url: String,
}

impl Otp {
    pub fn new(secret: String, url: String) -> Self {
        Self { secret, url }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OtpEnabled {
    pub(crate) on: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OtpVerification {
    pub(crate) token: String,
}
