use aead::OsRng;
use base64::Engine;
use base64::engine::general_purpose;
use pbkdf2::password_hash::{PasswordHasher, SaltString};
use pbkdf2::Pbkdf2;
use crate::errors::StateError;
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
        let output = Pbkdf2.hash_password(master_password_hash, salt.as_salt()).map_err(|_| StateError::PasswordHashError)?;
        Ok(output.to_string())
    }

    pub fn hash_user_id(profile_id: &[u8], consent_id: &String) -> Result<String, StateError> {
        let salt = SaltString::from_b64(&*general_purpose::STANDARD.encode(consent_id))
            .map_err(|_| StateError::PasswordHashError)?;
        let token_id = Pbkdf2.hash_password(profile_id, salt.as_salt()).map_err(|_| StateError::PasswordHashError)?;
        token_id.hash.and_then(|h| Some(h.to_string())).ok_or(StateError::HashIsNull)
    }

    pub fn generate_token(&self) -> Option<String> {
        let rand : Random<[u8; 57]> = rand::generate(&self.random_number_generator).ok()?;
        let rand_str = rand.expose();
        Some(rand_str.map(|v| v.to_string()).join(""))
    }

    pub fn generate_auth_code(&self) -> Option<String> {
        let rand : Random<[u8; 16]> = rand::generate(&self.random_number_generator).ok()?;
        let rand_str = rand.expose();
        Some(rand_str.map(|v| v.to_string()).join(""))
    }
}