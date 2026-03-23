use serde::{Deserialize, Serialize};

/**
OTP. Contains secret and url to send to frontend
*/
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Otp {
    secret: String,
    url: String,
}

impl Otp {
    /// created new OTP
    pub fn new(secret: String, url: String) -> Self {
        Self { secret, url }
    }
}

/**
Indicates if OTP is enabled
*/
#[derive(Serialize, Deserialize, Debug)]
pub struct OtpEnabled {
    pub(crate) on: bool,
}

/**
USed during OTP verification, contains OTP code
*/
#[derive(Serialize, Deserialize, Debug)]
pub struct OtpVerification {
    pub(crate) token: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_otp_new() {
        let secret = "secret".to_string();
        let url = "url".to_string();
        let expected = Otp {
            secret: secret.clone(),
            url: url.clone(),
        };
        let result = Otp::new(secret, url);
        assert_eq!(expected, result);
    }
}
