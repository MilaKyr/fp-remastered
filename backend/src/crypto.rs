use crate::errors::{RequestError, StateError};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::engine::general_purpose;
use base64::Engine;
use rand::distr::Uniform;
use sha2::Digest;
use rand::{rngs::ChaCha12Rng, rngs::SysRng, RngExt, SeedableRng};
use totp_rs::Secret;

/// URL safe base64 encoded characters
pub const URLSAFE_BASE64: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.";

/// Alphanumeric characters
pub const ALPHANUMERIC: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/**
Responsible for hashing the password and generating tokens
*/
#[derive(Debug, Clone)]
pub struct Crypto {}

impl Crypto {
    /// Generates salt from the OS thread
    pub fn generate_salt() -> SaltString {
        SaltString::generate(&mut OsRng)
    }

    /// Hashes password with Argon2 algorithm and random salt.
    /// Returns string
    pub fn hash_password(master_password_hash: &[u8]) -> Result<String, StateError> {
        let salt = Self::generate_salt();
        let argon2 = Argon2::default();
        let output = argon2
            .hash_password(master_password_hash, &salt)
            .map_err(|err| StateError::PasswordHashError(err))?;
        Ok(output.to_string())
    }

    /// Verifies if the provided string matches the hash
    /// If not, the Unauthorised error is returned
    pub fn verify_password(
        ciphertext: &String,
        master_password_hash: &[u8],
    ) -> Result<(), StateError> {
        let parsed_hash =
            PasswordHash::new(&ciphertext).map_err(|err| StateError::PasswordHashError(err))?;
        if Argon2::default()
            .verify_password(&*master_password_hash, &parsed_hash)
            .is_ok()
        {
            return Ok(());
        }
        Err(StateError::Request(RequestError::Unauthorised))
    }

    /// Hashes profile ID is with consent ID as a salt.
    /// Returns URL safe based64 encoded hash
    pub fn hash_user_id(profile_id: &[u8], consent_id: &String) -> Result<String, StateError> {
        // generate salt from the consent ID
        let salt = SaltString::from_b64(&*general_purpose::STANDARD.encode(consent_id))
            .map_err(|err| StateError::PasswordHashError(err))?;
        let argon2 = Argon2::default();
        let token_id = argon2
            .hash_password(profile_id, salt.as_salt())
            .map_err(|err| StateError::PasswordHashError(err))?;
        // selects only the hash as a string
        let hash = token_id
            .hash
            .and_then(|h| Some(h.to_string()))
            .ok_or(StateError::HashIsNull)?;
        Ok(base64_url::encode(&hash))
    }

    /// Generates token from ChaCha12 random number generator and
    /// samples characters from URLSAFE_BASE64
    /// Returns the sampled string of the requested length
    pub fn generate_token(len: usize) -> String {
        let mut rng = ChaCha12Rng::try_from_rng(&mut SysRng).unwrap();
        let uniform = Uniform::new(0, URLSAFE_BASE64.len()).unwrap();
        (0..len)
            .map(|_| {
                let idx = rng.sample(uniform);
                URLSAFE_BASE64[idx] as char
            })
            .collect()
    }

    /// Generates OTP secret from ChaCha12 random number generator and
    /// samples characters from RFC4648 alphabet
    /// Returns secret encoded base32 string
    pub fn get_secret() -> Result<Vec<u8>, StateError> {
        let mut rng = ChaCha12Rng::try_from_rng(&mut SysRng).unwrap();
        let data_byte: [u8; 21] = rng.random();
        let base32_string =
            base32::encode(base32::Alphabet::Rfc4648 { padding: false }, &data_byte);
        Secret::Encoded(base32_string)
            .to_bytes()
            .map_err(StateError::from)
    }

    /// Generates authorisation code
    pub fn generate_auth_code() -> String {
        Self::generate_token(64)
    }

    /// Generates login code for business
    pub fn generate_login_code() -> String {
        let mut rng = rand::rngs::StdRng::try_from_rng(&mut SysRng).unwrap();
        let uniform = Uniform::new(0, ALPHANUMERIC.len()).unwrap();
        (0..8)
            .map(|_| {
                let idx = rng.sample(uniform);
                ALPHANUMERIC[idx] as char
            })
            .collect()
    }

    /// Hash access token
    pub fn at_hash(access_token: &String) -> String {
        let hash = sha2::Sha256::digest(access_token.as_bytes());
        base64_url::encode(&hash[..16])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn test_hash_password() {
        let password = "abc".to_string();
        assert!(Crypto::hash_password(password.as_bytes()).is_ok());
    }

    #[test]
    fn test_verify_password() {
        let password = "abc".to_string();
        let hashed = Crypto::hash_password(password.as_bytes()).unwrap();
        assert!(Crypto::verify_password(&hashed, password.as_bytes()).is_ok());
    }

    #[test]
    fn test_verify_password_error() {
        let password = "abc".to_string();
        let wrong_password = "abcd".to_string();
        let hashed = Crypto::hash_password(password.as_bytes()).unwrap();
        assert!(Crypto::verify_password(&hashed, wrong_password.as_bytes()).is_err());
    }

    #[test]
    fn test_hash_user_id() {
        let profile_id = Uuid::new_v4();
        let consent_id = Uuid::new_v4().to_string();
        assert!(Crypto::hash_user_id(profile_id.as_bytes(), &consent_id).is_ok());
    }

    #[test]
    fn test_hash_user_id_is_same() {
        let profile_id = Uuid::new_v4().to_string();
        let consent_id = Uuid::new_v4().to_string();
        let hash1 = Crypto::hash_user_id(profile_id.clone().as_bytes(), &consent_id);
        let hash2 = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id).unwrap();
        assert_eq!(hash1.unwrap(), hash2);
    }

    #[test]
    fn test_generate_token() {
        let token = Crypto::generate_token(32);
        assert_eq!(token.len(), 32);
    }

    #[test]
    fn test_generate_auth_code() {
        let token = Crypto::generate_auth_code();
        assert_eq!(token.len(), 64);
    }

    #[test]
    fn test_generate_login_code() {
        let code = Crypto::generate_login_code();
        assert_eq!(code.len(), 8);
    }

    #[test]
    fn test_get_secret() {
        let code = Crypto::get_secret();
        assert!(code.is_ok());
    }

    #[test]
    fn test_at_hash() {
        let at_hash = Crypto::at_hash(&"access_token".to_string());
        assert_eq!(at_hash, "hrOQHuo3oE6FR82RIiX1SA".to_string());
    }
}
