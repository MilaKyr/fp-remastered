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

/**
Enum containing the possible JWT key types
*/
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum KeyType {
    RSA,
    ECDSA,
}

/**
Converts key type to string
*/
impl Display for KeyType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            KeyType::RSA => write!(f, "RSA"),
            KeyType::ECDSA => write!(f, "EC"),
        }
    }
}

/**
Consent's string to key type.
If fails, the JwtError is returned
*/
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

/**
Estimates the keytype from the JSON Web Key
*/
impl TryFrom<&Jwk> for KeyType {
    type Error = JwtError;

    fn try_from(value: &Jwk) -> Result<KeyType, Self::Error> {
        if value.n.is_some() && value.e.is_some() {
            Ok(KeyType::RSA)
        } else {
            Ok(KeyType::ECDSA)
        }
    }
}

impl KeyType {
    /// creates new key pair based on the key type
    pub fn new_keypair(&self) -> Result<(String, String), JwkError> {
        match self {
            KeyType::RSA => generate_rsa_keypair_pem(2048),
            KeyType::ECDSA => generate_es256_keypair_pem(),
        }
    }

    /// returns the path to the file with key
    pub fn path(&self) -> String {
        match self {
            KeyType::RSA => "rsa/rsa-access".to_string(),
            KeyType::ECDSA => "ecdsa/ecdsa-access".to_string(),
        }
    }

    /// returns the algorithm name for key type
    pub fn algorithm_name(&self) -> String {
        match self {
            KeyType::RSA => "RS256".to_string(),
            KeyType::ECDSA => "ES256".to_string(),
        }
    }

    /// returns the algorithm
    pub fn algorithm(&self) -> Algorithm {
        match self {
            KeyType::RSA => Algorithm::RS256,
            KeyType::ECDSA => Algorithm::ES256,
        }
    }

    /// generated the KID
    pub fn kid(&self) -> String {
        let mut rng = rand::rng();
        (0..7).map(|_| rng.sample(Alphanumeric) as char).collect()
    }

    /// created a JWK based on the type
    /// * `public_pem` - path to the public key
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

    /// created encoding key yo encode the JWT with
    pub fn get_encoding_key(&self, private_key_path: PathBuf) -> Result<EncodingKey, JwtError> {
        let bytes = fs::read(private_key_path)?;
        match self {
            KeyType::RSA => EncodingKey::from_rsa_pem(&bytes).map_err(JwtError::from),
            KeyType::ECDSA => EncodingKey::from_ec_pem(&bytes).map_err(JwtError::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::jwt::Jwt;
    use super::*;

    #[test]
    fn test_rsa_to_string() {
        assert_eq!(KeyType::RSA.to_string(), "RSA");
        let key= KeyType::from_str("RSA");
        assert!(key.is_ok());
        assert_eq!(key.unwrap(), KeyType::RSA);
    }

    #[test]
    fn test_ecdsa_to_string() {
        assert_eq!(KeyType::ECDSA.to_string(), "EC");
        let key= KeyType::from_str("EC");
        assert!(key.is_ok());
        assert_eq!(key.unwrap(), KeyType::ECDSA);
    }

    #[test]
    fn test_ecdsa_from_string_fails() {
        let key= KeyType::from_str("Unknown");
        assert!(key.is_err());
    }

    #[test]
    fn test_rsa_from_jwk() {
        let jwk = Jwt::generate_key(KeyType::RSA);
        assert!(jwk.is_ok());
        let keytype = KeyType::try_from(&jwk.unwrap());
        assert!(keytype.is_ok());
        assert_eq!(keytype.unwrap(), KeyType::RSA);
    }

    #[test]
    fn test_ecdsa_from_jwk() {
        let jwk = Jwt::generate_key(KeyType::ECDSA);
        assert!(jwk.is_ok());
        let keytype = KeyType::try_from(&jwk.unwrap());
        assert!(keytype.is_ok());
        assert_eq!(keytype.unwrap(), KeyType::ECDSA);
    }

    #[test]
    fn test_rsa_new_keypair() {
        let pair = KeyType::RSA.new_keypair();
        assert!(pair.is_ok());
        let unwrapped = pair.unwrap();
        assert!(!unwrapped.0.is_empty());
        assert!(!unwrapped.1.is_empty());
    }

    #[test]
    fn test_ecdsa_new_keypair() {
        let pair = KeyType::ECDSA.new_keypair();
        assert!(pair.is_ok());
        let unwrapped = pair.unwrap();
        assert!(!unwrapped.0.is_empty());
        assert!(!unwrapped.1.is_empty());
    }

    #[test]
    fn test_rsa_path() {
        let pair = KeyType::RSA.path();
        assert_eq!(pair, "rsa/rsa-access".to_string());
    }

    #[test]
    fn test_ecdsa_path() {
        let pair = KeyType::ECDSA.path();
        assert_eq!(pair, "ecdsa/ecdsa-access".to_string());
    }

    #[test]
    fn test_rsa_algorithm_name() {
        let name = KeyType::RSA.algorithm_name();
        assert_eq!(name, "RS256".to_string());
    }

    #[test]
    fn test_ecdsa_algorithm_name() {
        let name = KeyType::ECDSA.algorithm_name();
        assert_eq!(name, "ES256".to_string());
    }

    #[test]
    fn test_rsa_algorithm() {
        assert_eq!(KeyType::RSA.algorithm(), Algorithm::RS256);
    }

    #[test]
    fn test_ecdsa_algorithm() {
        assert_eq!(KeyType::ECDSA.algorithm(), Algorithm::ES256);
    }

    #[test]
    fn test_rsa_kid() {
        assert_eq!(KeyType::RSA.kid().len(), 7);
    }

    #[test]
    fn test_ecdsa_kid() {
        assert_eq!(KeyType::ECDSA.kid().len(), 7);
    }

    #[test]
    fn test_rsa_build() {
        let pair = KeyType::RSA.new_keypair().unwrap();
        let key = KeyType::RSA;
        let key = key.build(pair.1);
        assert!(key.is_ok());
    }

    #[test]
    fn test_rsa_build_fails() {
        let key = KeyType::RSA;
        let key = key.build("Unknown".to_string());
        assert!(key.is_err());
    }

    #[test]
    fn test_ecdsa_build() {
        let pair = KeyType::ECDSA.new_keypair().unwrap();
        let key = KeyType::ECDSA;
        let key = key.build(pair.1);
        assert!(key.is_ok());
    }

    #[test]
    fn test_ecdsa_build_fails() {
        let key = KeyType::ECDSA;
        let key = key.build("Unknown".to_string());
        assert!(key.is_err());
    }

    #[test]
    fn test_get_encoding_key() {
        let ec = KeyType::ECDSA;
        assert!(ec.get_encoding_key(PathBuf::default()).is_err())
    }

}
