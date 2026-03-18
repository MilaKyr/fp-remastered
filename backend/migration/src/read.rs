#[allow(dead_code)]

use std::env::current_dir;
use std::fs;
use std::fs::File;
use std::path::{PathBuf};
use serde::Deserialize;

use uuid::Uuid;
use entity::sea_orm_active_enums::{ScopeType, OidcAuthMethod, ConsentStatus, VerificationStatus};
use crate::errors::SeedingError;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};

#[derive(Deserialize, Debug)]
pub struct RpClaim {
    pub name: ScopeType,
    pub optional: bool,
    pub purpose: String,
}

#[derive(Deserialize, Debug)]
pub struct RP {
    pub id: Option<Uuid>,
    pub name: String,
    pub status: VerificationStatus,
    pub logo_name: String,
    pub auth_method: OidcAuthMethod,
    pub contact_email: String,
    pub documents: Vec<String>,
    pub redirect_uri: Vec<String>,
    pub claims: Vec<RpClaim>,
    pub secret: String,
    pub key: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct UserAuth {
    pub email: String,
    pub hashed_password_key: String,
    pub protected_symmetric_key: String,
}


#[derive(Deserialize, Debug)]
pub struct SharedClaim {
    pub name: ScopeType,
    pub value: String,
    pub original_value: String,
}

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

#[derive(Deserialize, Debug)]
pub struct Claim {
    pub name: ScopeType,
    pub value: String,
}


#[derive(Deserialize, Debug)]
pub struct Profile {
    pub category: String,
    pub claims: Vec<Claim>,
    pub shared_company: Vec<SharedCompany>
}

#[derive(Deserialize, Debug)]
pub struct User {
    pub auth: UserAuth,
    pub avatar: Option<String>,
    pub username: Option<String>,
    pub name: Option<String>,
    pub profiles: Vec<Profile>
}

#[derive(Deserialize, Debug)]
pub struct Data {
    pub rps: Vec<RP>,
    pub users: Vec<User>
}


pub fn read_file() -> Result<Data, SeedingError> {
    let current_path = current_dir().map_err(|err| SeedingError::IOError(err))?;
    let file = File::open(current_path.join("migration/data").join("data.json")).map_err(SeedingError::IOError)?;
    serde_json::from_reader(file).map_err(SeedingError::SerdeJsonError)
}

pub fn documents_directory(rp_id: Uuid) -> Result<PathBuf, SeedingError> {
    let current_dir = current_dir().map_err(SeedingError::IOError)?;
    let full_path = current_dir.join("migration/data").join(&rp_id.to_string());
    let prefix = full_path.parent().ok_or(SeedingError::PathError)?;
    fs::create_dir_all(prefix).map_err(SeedingError::IOError)?;
    Ok(full_path)
}


pub fn backend_hash_password(password: &String) -> String {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let output = argon2.hash_password(&password.as_bytes(), &salt).expect("Failed to hash password");
    output.to_string()
}



