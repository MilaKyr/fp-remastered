use std::collections::HashMap;
use std::env::current_dir;
use std::fs::write;
use std::path::PathBuf;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation};
use jwk_kit::jwk::{create_jwks, Jwk, Jwks};
use rand::{rng, Rng};
use time::{Duration, UtcDateTime};
use uuid::Uuid;
use crate::data_models::{IdToken, KeyType};
use crate::errors::JwtError;
use std::env;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Jwt {
    path: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CookieToken {
    sub: Uuid,
    exp: i64
}

impl CookieToken {
    pub fn user_id(&self) -> &Uuid {
        &self.sub
    }
}

pub fn generate_user_jwt(user_id: Uuid) -> Result<String, JwtError> {
    let expiration = UtcDateTime::now()
        .checked_add(Duration::seconds(3600))
        .expect("Failed to generate expiration time")
        .unix_timestamp();
    let secret = env::var("USER_JWT_SECRET").expect("Failed to find USER_JWT_SECRET in .env");
    let token = CookieToken {
        sub: user_id,
        exp: expiration
    };

    let encoded = encode(&Header::default(), &token, &EncodingKey::from_secret((&secret).as_ref()))?;
    Ok(encoded)
}

pub fn is_valid(cookie: &CookieToken) -> bool {
    cookie.exp > UtcDateTime::now().unix_timestamp()
}
pub fn decode_token(token: &str) -> Result<TokenData<CookieToken>, JwtError> {
    let secret = env::var("USER_JWT_SECRET").expect("Failed to find USER_JWT_SECRET in .env");
    let decoded = decode::<CookieToken>(
        token,
        &DecodingKey::from_secret((&secret).as_ref()),
        &Validation::new(Algorithm::HS256))?;
    Ok(decoded)
}



impl Jwt {

    pub fn new(path: String) -> Self {
        Self {
            path: path.to_string(),
        }
    }

    fn get_path_to_private(key_type: &KeyType) -> Result<PathBuf, JwtError> {
        let current_dir = current_dir()?;
        let key_path = key_type.path();
        Ok(current_dir.join(format!("{}-private.pem", &key_path)))
    }

    fn get_path_to_public(key_type: &KeyType) -> Result<PathBuf, JwtError> {
        let current_dir = current_dir()?;
        let key_path = key_type.path();
        Ok(current_dir.join(format!("{}-private.pem", &key_path)))
    }

    fn save_keypair(key_type: &KeyType) -> Result<String, JwtError> {
        let (private_pem, public_pem) = key_type.new_keypair()?;
        let private_path = Jwt::get_path_to_private(&key_type)?;
        let public_path = Jwt::get_path_to_public(&key_type)?;
        write(private_path, &private_pem)?;
        write(public_path, &public_pem)?;
        Ok(public_pem)
    }

    fn generate_key(key_type: KeyType) -> Result<Jwk, JwtError> {
        let public_pem = Jwt::save_keypair(&key_type)?;
        key_type.build(public_pem)
    }

    pub fn generate_keys(&self) -> Result<Jwks, JwtError> {
        let rsa_jwk = Jwt::generate_key(KeyType::RSA)?;
        let ecdsa_jwk = Jwt::generate_key(KeyType::ECDSA)?;
        Ok(create_jwks(vec![rsa_jwk, ecdsa_jwk]))
    }

    pub fn encode(&self, id_token: &IdToken, token_kids: HashMap<KeyType, String>) -> Result<String, JwtError> {
        let key_type = if rng().random::<bool>() { KeyType::RSA } else { KeyType::ECDSA };
        let private_key_path = Jwt::get_path_to_private(&key_type)?;
        let key = key_type.get_encoding_key(private_key_path)?;
        let mut header = Header::new(key_type.algorithm());
        header.kid = token_kids.get(&key_type).cloned();
        encode(&header, id_token, &key).map_err(JwtError::from)
    }
}