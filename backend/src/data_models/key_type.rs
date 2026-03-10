use crate::errors::JwtError;
use jsonwebtoken::{Algorithm, EncodingKey};
use jwk_kit::error::JwkError;
use jwk_kit::generator::ecdsa::{extract_es256_coordinates, generate_es256_keypair_pem};
use jwk_kit::generator::rsa::{extract_rsa_n_e, generate_rsa_keypair_pem};
use jwk_kit::jwk::{Jwk, JwkBuilder};
use rand::distr::Alphanumeric;
use rand::{RngExt};
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum KeyType {
    RSA,
    ECDSA,
}

impl Display for KeyType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            KeyType::RSA => write!(f, "RSA"),
            KeyType::ECDSA => write!(f, "EC"),
        }
    }
}

impl FromStr for KeyType {
    type Err = JwtError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "RSA" => Ok(KeyType::RSA),
            "EC" => Ok(KeyType::ECDSA),
            _ => Err(JwtError::UnknownKeyType),
        }
    }
}

impl TryFrom<&Jwk> for KeyType {
    type Error = JwtError;

    fn try_from(value: &Jwk) -> Result<KeyType, Self::Error> {
        if value.n.is_some() && value.e.is_some() {
            Ok(KeyType::RSA)
        } else if value.x.is_some() && value.y.is_some() {
            Ok(KeyType::ECDSA)
        } else {
            Err(JwtError::UnknownKeyType)
        }
    }
}

impl KeyType {
    pub fn new_keypair(&self) -> Result<(String, String), JwkError> {
        match self {
            KeyType::RSA => generate_rsa_keypair_pem(2048),
            KeyType::ECDSA => generate_es256_keypair_pem(),
        }
    }

    pub fn path(&self) -> String {
        match self {
            KeyType::RSA => "rsa/rsa-access".to_string(),
            KeyType::ECDSA => "ecdsa/ecdsa-access".to_string(),
        }
    }

    pub fn algorithm_name(&self) -> String {
        match self {
            KeyType::RSA => "RS256".to_string(),
            KeyType::ECDSA => "ES256".to_string(),
        }
    }

    pub fn algorithm(&self) -> Algorithm {
        match self {
            KeyType::RSA => Algorithm::RS256,
            KeyType::ECDSA => Algorithm::ES256,
        }
    }

    pub fn kid(&self) -> String {
        let mut rng = rand::rng();
        (0..7).map(|_| rng.sample(Alphanumeric) as char).collect()
    }

    pub fn build(&self, public_pem: String) -> Result<Jwk, JwtError> {
        let kid = self.kid();
        match self {
            KeyType::RSA => {
                let (n_b64, e_b64) = extract_rsa_n_e(&public_pem)?;
                JwkBuilder::new(&self.to_string())
                    .set_key_use("sig")
                    .set_algorithm(&self.algorithm_name())
                    .set_key_id(&kid)
                    .set_modulus(&n_b64)
                    .set_exponent(&e_b64)
                    .build()
                    .map_err(JwtError::from)
            }
            KeyType::ECDSA => {
                let (x, y) = extract_es256_coordinates(&public_pem)?;
                JwkBuilder::new(&self.to_string())
                    .set_key_use("sig")
                    .set_algorithm(&self.algorithm_name())
                    .set_key_id(&kid)
                    .set_curve_type("P-256")
                    .set_x_coordinate(&x)
                    .set_y_coordinate(&y)
                    .build()
                    .map_err(JwtError::from)
            }
        }
    }

    pub fn get_encoding_key(&self, private_key_path: PathBuf) -> Result<EncodingKey, JwtError> {
        let bytes = fs::read(private_key_path)?;
        match self {
            KeyType::RSA => EncodingKey::from_rsa_pem(&bytes).map_err(JwtError::from),
            KeyType::ECDSA => EncodingKey::from_ec_pem(&bytes).map_err(JwtError::from),
        }
    }
}
