mod redis_db;
mod utils;
pub mod postgres;

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use jwk_kit::jwk::Jwks;
use sea_orm::DatabaseConnection;
use uuid::Uuid;
pub use redis_db::SSODb;
pub use postgres::SQLDb;
use crate::data_models::{AcceptedScope, AccessHistory, AccessHistoryBrief, Client as ClientModel, Client, Consent, ConsentFull, LoggedUserModel, NewProfile, Profile, TokenType, RegisteredScope, User, PKCE, IdToken, KeyType};
use crate::data_models::scope::ScopeType;
use crate::database::postgres::partial_models::{TokenClientInfo, TokenInfoModel};
use crate::errors::DatabaseError;

#[derive(Debug, Clone)]
pub struct Database {
    sql_db: SQLDb,
    sso_db: SSODb
}

impl Database {
    pub fn new(conn: DatabaseConnection, redis_conn: redis::Client) -> Self {
        Self {
            sql_db: SQLDb::new(conn),
            sso_db: SSODb::new(redis_conn)
        }
    }

    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, DatabaseError> {
        self.sql_db.get_user(user_id).await
    }

    pub async fn update_user(&self, user: User) -> Result<User, DatabaseError> {
        self.sql_db.update_user(user).await
    }

    pub async fn delete_user(&self, user_id: Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_user(user_id).await
    }

    pub async fn user_exists(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        self.sql_db.user_exists(user_id).await
    }
    pub async fn get_jwks(&self) -> Result<Jwks, DatabaseError> {
        self.sso_db.get_jwks().await
    }

    pub async fn save_redirect_url_auth(&self, client: &ClientModel) -> Result<(), DatabaseError> {
        self.sso_db.save_redirect(client).await
    }

    pub async fn validate_redirect_url_auth(&self, client: &ClientModel) -> Result<(), DatabaseError> {
        let saved_uri = self.sso_db.get_redirect(client).await?;
        if saved_uri == client.redirect_uri {
            return Ok(());
        }
        Err(DatabaseError::NotFound("URI".to_string()))
    }

    pub async fn save_auth_code(&self, auth_code: &String, consent_id: Uuid) -> Result<(), DatabaseError> {
        self.sso_db.save_auth_code(auth_code, consent_id).await
    }

    pub async fn validate_auth_code(&self, code: &String) -> Result<Uuid, DatabaseError> {
        // get consent_id
        let saved_consent_id = self.sso_db.get_auth_code(&code).await?;
        // check if client matches RP from consent
        let consent_uuid = Uuid::from_str(&saved_consent_id)?;
        if self.sql_db.check_consent_exists(&consent_uuid).await? {
            return Ok(consent_uuid);
        }
        Err(DatabaseError::NotFound("UUID".to_string()))
    }

    pub async fn save_nonce(&self, client: &ClientModel, nonce: &String) -> Result<(), DatabaseError> {
        self.sso_db.save_nonce(client, nonce).await
    }

    pub async fn get_nonce(&self, client: &ClientModel) -> Result<Option<String>, DatabaseError> {
        self.sso_db.get_nonce(client).await
    }

    pub async fn save_pkce(&self,client: &ClientModel, pkce: String) -> Result<(), DatabaseError> {
        self.sso_db.save_pkce(client, &pkce).await
    }

    pub async fn get_pkce(&self, client: &ClientModel) -> Result<PKCE, DatabaseError> {
        self.sso_db.get_pkce(&client).await
    }

    pub async fn save_open_id(&self, client: &ClientModel) -> Result<(), DatabaseError> {
        self.sso_db.save_in_openid(client).await
    }

    pub async fn has_open_id(&self, client: &ClientModel) -> Result<bool, DatabaseError> {
        self.sso_db.is_in_openid(client).await
    }

    pub async fn delete_after_token(&self, client: &ClientModel, auth_code: String) -> Result<(), DatabaseError> {
        self.sso_db.delete_all_for(client, auth_code).await
    }

    pub async fn  validate_client(&self, client: &ClientModel) -> Result<(), DatabaseError> {
        self.sql_db.validate_client(client).await
    }

    pub async fn validate_redirect_url(&self, client: &ClientModel) -> Result<(), DatabaseError> {
        self.sql_db.validate_redirect_url(client).await
    }

    pub async fn get_client_key(&self, client: &ClientModel) -> Result<String, DatabaseError> {
        self.sql_db.get_client_key(client).await
    }

    pub async fn get_registered_scopes(&self, client: &ClientModel) -> Result<Vec<RegisteredScope>, DatabaseError> {
        self.sql_db.get_registered_scopes(client).await
    }

    pub async fn get_available_scopes(&self, consent_id: &Uuid) -> Result<Vec<AcceptedScope>, DatabaseError> {
        self.sql_db.get_available_scopes(consent_id).await
    }

    pub async fn save_tokens(&self, consent_id: &Uuid, access_token: String, refresh_token: String,
                                requested_scope: &HashSet<ScopeType>) -> Result<(), DatabaseError> {
        self.sql_db.save_tokens(consent_id, access_token, refresh_token, requested_scope).await
    }

    pub async fn create_consent(&self, user_id: &Uuid, consent: &Consent) -> Result<Uuid, DatabaseError> {
        self.sql_db.create_consent(user_id, consent).await
    }

    pub async fn login_user(&self, email: &String) -> Result<LoggedUserModel, DatabaseError> {
        self.sql_db.login_user(email).await
    }

    pub async fn register_user(&self, email: &String,
                          name: &String, surname: &String,
                               password: String,
                          protected_symmetric_key: String) -> Result<Uuid, DatabaseError> {
        self.sql_db.register_user(email, name, surname, password, protected_symmetric_key).await
    }

    pub async fn get_profile_id_from_consent(&self, consent_id: &Uuid) -> Result<Uuid, DatabaseError> {
        self.sql_db.get_profile_id_from_consent(consent_id).await
    }

    pub async fn delete_profile(&self, profile_id: Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_profile(profile_id).await
    }

    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, DatabaseError> {
        self.sql_db.get_profiles_for(user_id).await
    }

    pub async fn get_profile(&self, profile_id: &Uuid) -> Result<Profile, DatabaseError> {
        self.sql_db.get_profile(profile_id).await
    }

    pub async fn update_profile(&self, profile: Profile) -> Result<Profile, DatabaseError> {
        self.sql_db.update_profile(profile).await
    }

    pub async fn create_profile(&self, profile: NewProfile) -> Result<Profile, DatabaseError> {
        self.sql_db.create_profile(profile).await
    }

    pub async fn get_access_history_for_user(&self, user_id: Uuid) -> Result<Vec<AccessHistoryBrief>, DatabaseError> {
        self.sql_db.get_access_history_for_user(user_id).await
    }

    pub async fn get_access_history_for_consent(&self, consent_id: Uuid) -> Result<AccessHistory, DatabaseError> {
        self.sql_db.get_access_history_for_consent(consent_id).await
    }

    pub async fn get_consent(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<ConsentFull, DatabaseError> {
        self.sql_db.get_consent(user_id, consent_id).await
    }

    pub async fn revoke_consent(&self, user_id: Uuid, consent_id: Uuid) -> Result<(), DatabaseError> {
        self.sql_db.revoke_consent(user_id, consent_id).await
    }

    pub async fn change_expiration(&self, user_id: Uuid, consent_id: Uuid, days: u32) -> Result<(), DatabaseError> {
        self.sql_db.change_expiration(user_id, consent_id, days).await
    }

    pub async fn edit_shared_claims(&self, user_id: Uuid, consent_id: Uuid, scopes: Vec<AcceptedScope>) -> Result<(), DatabaseError> {
        self.sql_db.edit_shared_claims(user_id, consent_id, scopes).await
    }

    pub async fn delete_token(&self, client: &ClientModel, token: &String) -> Result<(), DatabaseError> {
        self.sql_db.delete_token(client, token).await
    }

    pub async fn introspect_token(&self, client: &Client, token: &String,
                                  token_type: &Option<TokenType>) -> Result<Option<TokenInfoModel>, DatabaseError> {
        self.sql_db.introspect_token(client, token, token_type).await
    }

    pub async fn get_token_client_info(&self, client_id: &Uuid) -> Result<TokenClientInfo, DatabaseError> {
        self.sql_db.get_token_client_info(client_id).await
    }

    pub async fn save_jwks(&self, jwks: Jwks) -> Result<(), DatabaseError> {
        self.sso_db.save_jwks(jwks).await
    }

    pub async fn save_id_token(&self, consent_id: &Uuid, token: &String, id_token: &IdToken
    ) -> Result<(), DatabaseError> {
        self.sql_db.save_id_token(consent_id, token, id_token).await
    }

    pub async fn get_jwks_kids(&self) -> Result<HashMap<KeyType, String>, DatabaseError> {
        self.sso_db.get_jwks_kids().await
    }

    pub async fn check_refresh_token_exists(&self, client: &ClientModel, token: &String) -> Result<Option<Uuid>, DatabaseError> {
        self.sql_db.check_refresh_token_exists(client, token).await
    }

    pub async fn delete_consent_tokens(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_consent_tokens(consent_id).await
    }

    pub async fn get_assigned_scope_for_token(&self, token: &String) -> Result<Vec<ScopeType>, DatabaseError> {
        let assigned_tokens = self.sql_db.get_assigned_scope_for_token(token).await?;
        Ok(assigned_tokens.into_iter().map(|t| t.into()).collect())
    }

    pub async fn check_access_token_exists(&self, token: &String) -> Result<Option<Uuid>, DatabaseError> {
        self.sql_db.check_access_token_exists(token).await
    }
}
