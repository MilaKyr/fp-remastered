use crate::data_models::{IdToken, KeyType};
use crate::errors::JwtError;
use jsonwebtoken::{encode, Header};
use jwk_kit::jwk::{create_jwks, Jwk, Jwks};
use rand::{rng, RngExt};
use std::collections::HashMap;
use std::env::current_dir;
use std::fs;
use std::fs::write;
use std::path::PathBuf;

/**
Responsible for JSON Web Token generation, signing
*/
#[derive(Debug, Clone)]
pub struct Jwt {}

impl Jwt {
    /// Returns path to the private key
    fn get_path_to_private(key_type: &KeyType) -> Result<PathBuf, JwtError> {
        let current_dir = current_dir()?;
        let key_path = key_type.path();
        let full_path = current_dir.join(format!("{}-private.pem", &key_path));
        let prefix = full_path.parent().ok_or(JwtError::CreateDirectoryFailed)?;
        fs::create_dir_all(prefix)?;
        Ok(full_path)
    }

    /// Returns path to the public key
    fn get_path_to_public(key_type: &KeyType) -> Result<PathBuf, JwtError> {
        let current_dir = current_dir()?;
        let key_path = key_type.path();
        let full_path = current_dir.join(format!("{}-public.pem", &key_path));
        let prefix = full_path.parent().ok_or(JwtError::CreateDirectoryFailed)?;
        fs::create_dir_all(prefix)?;
        Ok(full_path)
    }

    /// Save generated key pair
    fn save_keypair(key_type: &KeyType) -> Result<String, JwtError> {
        let (private_pem, public_pem) = key_type.new_keypair()?;
        let private_path = Jwt::get_path_to_private(&key_type)?;
        let public_path = Jwt::get_path_to_public(&key_type)?;
        write(private_path, &private_pem)?;
        write(public_path, &public_pem)?;
        Ok(public_pem)
    }

    /// Generates key pair
    pub(crate) fn generate_key(key_type: KeyType) -> Result<Jwk, JwtError> {
        let public_pem = Jwt::save_keypair(&key_type)?;
        key_type.build(public_pem)
    }

    /// Generate RSA and ECDSA key-pairs
    pub fn generate_keys() -> Result<Jwks, JwtError> {
        let rsa_jwk = Jwt::generate_key(KeyType::RSA)?;
        let ecdsa_jwk = Jwt::generate_key(KeyType::ECDSA)?;
        Ok(create_jwks(vec![rsa_jwk, ecdsa_jwk]))
    }

   /// Encodes ID token with selected key
    pub fn encode(
        id_token: &IdToken,
        token_kids: HashMap<KeyType, String>,
    ) -> Result<String, JwtError> {
        let key_type = if rng().random::<bool>() {
            KeyType::RSA
        } else {
            KeyType::ECDSA
        };
        let private_key_path = Jwt::get_path_to_private(&key_type)?;
        let key = key_type.get_encoding_key(private_key_path)?;
        let mut header = Header::new(key_type.algorithm());
        header.kid = token_kids.get(&key_type).cloned();
        encode(&header, id_token, &key).map_err(JwtError::from)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_path_to_private_rsa() {
        let path = Jwt::get_path_to_private(&KeyType::RSA);
        assert!(path.is_ok());
        let current_dir = current_dir().unwrap();
        assert_eq!(path.unwrap(), current_dir.join("rsa/rsa-access-private.pem"))
    }

    #[test]
    fn test_get_path_to_public_rsa() {
        let path = Jwt::get_path_to_public(&KeyType::RSA);
        assert!(path.is_ok());
        let current_dir = current_dir().unwrap();
        assert_eq!(path.unwrap(), current_dir.join("rsa/rsa-access-public.pem"))
    }

    #[test]
    fn test_get_path_to_private_ecdsa() {
        let path = Jwt::get_path_to_private(&KeyType::ECDSA);
        assert!(path.is_ok());
        let current_dir = current_dir().unwrap();
        assert_eq!(path.unwrap(), current_dir.join("ecdsa/ecdsa-access-private.pem"))
    }

    #[test]
    fn test_get_path_to_public_ecdsa() {
        let path = Jwt::get_path_to_public(&KeyType::ECDSA);
        assert!(path.is_ok());
        let current_dir = current_dir().unwrap();
        assert_eq!(path.unwrap(), current_dir.join("ecdsa/ecdsa-access-public.pem"))
    }

    #[test]
    fn test_generate_keys() {
        let keys = Jwt::generate_keys();
        assert!(keys.is_ok());
        let unwrapped = keys.unwrap();
        assert_eq!(unwrapped.keys.len(), 2 );
    }
}
