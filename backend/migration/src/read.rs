#[allow(dead_code)]

use std::env::current_dir;
use std::fs::File;
use serde::Deserialize;

use uuid::Uuid;
use entity::sea_orm_active_enums::{ScopeType, OidcAuthMethod, ConsentStatus, VerificationStatus};
use crate::errors::SeedingError;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};


/**
RP claims
*/
#[derive(Deserialize, Debug)]
pub struct RpClaim {
    pub name: ScopeType,
    pub optional: bool,
    pub purpose: String,
}

/**
Relying party
*/
#[derive(Deserialize, Debug)]
pub struct RP {
    pub id: Option<Uuid>,
    pub name: String,
    pub status: VerificationStatus,
    pub logo_name: String,
    pub auth_method: OidcAuthMethod,
    pub contact_email: String,
    pub redirect_uri: Vec<String>,
    pub claims: Vec<RpClaim>,
    pub secret: String,
    pub key: Option<String>,
}

/**
User authentication information
*/
#[derive(Deserialize, Debug)]
pub struct UserAuth {
    pub email: String,
    pub hashed_password_key: String,
    pub protected_symmetric_key: String,
}

/**
Shared claims
*/
#[derive(Deserialize, Debug)]
pub struct SharedClaim {
    pub name: ScopeType,
    pub value: String,
    pub original_value: String,
}

/**
Shared company
*/
#[derive(Deserialize, Debug)]
pub struct SharedCompany {
    pub company: String,
    pub status: ConsentStatus,
    pub key: String,
    pub expires: String,
    pub created: String,
    pub access_history: Vec<String>,
    pub shared_claims: Vec<SharedClaim>,
}

/**
Claim
*/
#[derive(Deserialize, Debug)]
pub struct Claim {
    pub name: ScopeType,
    pub value: String,
}


/**
Profile information
*/
#[derive(Deserialize, Debug)]
pub struct Profile {
    pub category: String,
    pub claims: Vec<Claim>,
    pub shared_company: Vec<SharedCompany>
}

/**
User information
*/
#[derive(Deserialize, Debug)]
pub struct User {
    pub auth: UserAuth,
    pub avatar: Option<String>,
    pub username: Option<String>,
    pub name: Option<String>,
    pub profiles: Vec<Profile>
}

/**
Full data about users and relying parties
*/
#[derive(Deserialize, Debug)]
pub struct Data {
    pub rps: Vec<RP>,
    pub users: Vec<User>
}

/**
Function that reads the data file 
*/
pub fn read_file() -> Result<Data, SeedingError> {
    let current_path = current_dir().map_err(|err| SeedingError::IOError(err))?;
    let file = File::open(current_path.join("migration/data").join("data.json")).map_err(SeedingError::IOError)?;
    serde_json::from_reader(file).map_err(SeedingError::SerdeJsonError)
}


/**
Hashes the password
* `password` - password to hash
*/
pub fn backend_hash_password(password: &String) -> String {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let output = argon2.hash_password(&password.as_bytes(), &salt).expect("Failed to hash password");
    output.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_hash_password() {
        let data = backend_hash_password(&"abc".to_string());
        assert!(!data.is_empty());
    }
}


