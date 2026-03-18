use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, PartialEq, Eq)]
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
