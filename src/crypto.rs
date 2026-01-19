use base64::Engine;
use base64::engine::general_purpose;
use argon2::{
    password_hash::{
        rand_core::OsRng,
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString
    },
    Argon2
};
use crate::errors::{RequestError, StateError};
use ring::rand;
use ring::rand::SystemRandom;
use ring::rand::Random;

#[derive(Debug, Clone)]
pub struct Crypto {
    random_number_generator: SystemRandom
}

impl Crypto {

    pub fn new() -> Self {
        Self {
            random_number_generator: SystemRandom::new()
        }
    }

    pub fn generate_salt() -> SaltString {
        SaltString::generate(&mut OsRng)
    }

    pub fn hash_password(master_password_hash: &[u8]) -> Result<String, StateError> {
        let salt = Self::generate_salt();
        println!("generated salt");
        let argon2 = Argon2::default();
        println!("argon2");
        let output = argon2.hash_password(master_password_hash, &salt).map_err(|err| StateError::PasswordHashError(err))?;
        println!("hashed output ");
        Ok(output.to_string())
    }

    pub fn verify_password(ciphertext: &String, master_password_hash: &[u8]) -> Result<(), StateError> {
        let parsed_hash = PasswordHash::new(&ciphertext).map_err(|err| StateError::PasswordHashError(err))?;
        if Argon2::default().verify_password(&*master_password_hash, &parsed_hash).is_ok() {
            return Ok(());
        }
        Err(StateError::Request(RequestError::Unauthorised))
    }

    pub fn hash_user_id(profile_id: &[u8], consent_id: &String) -> Result<String, StateError> {
        let salt = SaltString::from_b64(&*general_purpose::STANDARD.encode(consent_id))
            .map_err(|err| StateError::PasswordHashError(err))?;
        let argon2 = Argon2::default();
        let token_id = argon2.hash_password(profile_id, salt.as_salt()).map_err(|err| StateError::PasswordHashError(err))?;
        token_id.hash.and_then(|h| Some(h.to_string())).ok_or(StateError::HashIsNull)
    }

    pub fn generate_token(&self) -> Option<String> {
        let rand : Random<[u8; 20]> = rand::generate(&self.random_number_generator).ok()?;
        let rand_str = rand.expose();
        Some(rand_str.map(|v| v.to_string()).join(""))
    }

    pub fn generate_auth_code(&self) -> Option<String> {
        let rand : Random<[u8; 5]> = rand::generate(&self.random_number_generator).ok()?;
        let rand_str = rand.expose();
        Some(rand_str.map(|v| v.to_string()).join(""))
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;
    use super::*;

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
        let crypto = Crypto::new();
        let token = crypto.generate_token().unwrap();
        assert!(token.len() >= 40 && token.len() < 62);
    }

    #[test]
    fn test_generate_auth_code() {
        let crypto = Crypto::new();
        let token = crypto.generate_auth_code().unwrap();
        assert!(token.len() > 8 && token.len() < 20);
    }
}