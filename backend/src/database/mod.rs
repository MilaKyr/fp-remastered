pub mod postgres;
mod redis_db;
mod utils;
mod test;

use crate::data_models::relying_party::RelyingPartyEncrypted;
use crate::data_models::scope::ScopeType;
use crate::data_models::user::{LoggedUserModel, PartialUserUpload};
use crate::data_models::{AcceptedScope, Client as ClientModel, Client, Consent, ConsentFull, ConsentItem, KeyType, LoginHistory, Profile, ProfileCategory, ProfileScopeIds, RegisteredScope, RelyingPartyUserBrief, RequestedScope, UpdatedClaims, TokenType, UploadProfile, User, PKCE, FlatSharedProfile};
use crate::database::postgres::partial_models::{ClientCredentials, ClientKeys, TokenInfoModel};
use crate::errors::DatabaseError;
use jwk_kit::jwk::Jwks;
pub use postgres::SQLDb;
pub use redis_db::SSODb;
use sea_orm::DatabaseConnection;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use time::{Date, OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;
use entity::sea_orm_active_enums::{OidcAuthMethod};
use crate::data_models::business::{NewClient, OIDCAuthMethod};
use crate::routes::RegistrationCredentials;

/**
Main database interface
*/
#[derive(Debug, Clone)]
pub struct Database {
    sql_db: SQLDb,
    sso_db: SSODb,
}

impl Database {
    /// Creates new Database
    pub fn new(conn: DatabaseConnection, redis_conn: redis::Client) -> Self {
        Self {
            sql_db: SQLDb::new(conn),
            sso_db: SSODb::new(redis_conn),
        }
    }

    /// Gets user
    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, DatabaseError> {
        self.sql_db.get_user(user_id).await
    }

    /// Verifies user
    pub async fn verify_user(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        self.sql_db.verify_user(user_id).await
    }

    /// Set's user's last authentication datetime
    pub async fn set_last_auth(
        &self,
        auth_id: &Uuid,
        time: OffsetDateTime,
    ) -> Result<(), DatabaseError> {
        let primitive = PrimitiveDateTime::new(time.date(), time.time());
        self.sql_db.set_last_auth(auth_id, primitive).await
    }

    /// Gets user's last authentication datetime
    pub async fn get_last_auth(
        &self,
        consent_id: &Uuid,
    ) -> Result<PrimitiveDateTime, DatabaseError> {
        self.sql_db.get_last_auth(consent_id).await
    }

    /// Deletes user
    pub async fn delete_user(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_user(user_id).await
    }

    /// Saves OTP secret
    pub async fn save_otp_secret(
        &self,
        user_id: &Uuid,
        secret: &String,
    ) -> Result<(), DatabaseError> {
        self.sql_db.save_otp_secret(user_id, secret).await
    }

    /// Gets OTP secret
    pub async fn get_otp_secret(&self, user_id: &Uuid) -> Result<String, DatabaseError> {
        self.sql_db.get_otp_secret(user_id).await
    }

    /// Disables OTP
    pub async fn disable_otp(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.setup_otp(user_id, false).await
    }

    /// Enables OTP
    pub async fn enable_otp(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.setup_otp(user_id, true).await
    }

    /// Checks if OTP is enabled
    pub async fn enabled_otp(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        self.sql_db.enabled_otp(user_id).await
    }

    /// Saves security (recovery) codes for 2FA
    pub async fn save_security_codes(
        &self,
        user_id: &Uuid,
        security_codes: &Vec<String>,
    ) -> Result<(), DatabaseError> {
        self.sql_db
            .save_security_codes(user_id, security_codes)
            .await
    }

    /// Checks the security (recovery) code in the database
    pub async fn use_security_code(
        &self,
        user_id: &Uuid,
        security_code: &String,
    ) -> Result<(), DatabaseError> {
        self.sql_db.use_security_code(user_id, security_code).await
    }

    /// Partially updates the user
    pub async fn update_user_partially(
        &self,
        user_id: &Uuid,
        partial_user_upload: PartialUserUpload,
    ) -> Result<(), DatabaseError> {
        self.sql_db
            .update_user_partially(user_id, partial_user_upload)
            .await
    }

    /// Enables/disables login history
    pub async fn set_login(&self, user_id: &Uuid, on: bool) -> Result<(), DatabaseError> {
        self.sql_db.set_login(user_id, on).await
    }

    /// Gets login history
    pub async fn get_login_history(&self, user_id: &Uuid) -> Result<LoginHistory, DatabaseError> {
        self.sql_db.get_login_history(user_id).await
    }

    /// Records login history if enabled
    pub async fn try_record_login_history(
        &self,
        user_id: &Uuid,
        time: OffsetDateTime,
        user_agent: String,
    ) -> Result<(), DatabaseError> {
        let primitive = PrimitiveDateTime::new(time.date(), time.time());
        self.sql_db
            .try_record_login_history(user_id, primitive, user_agent)
            .await
    }

    /// Get JWKS
    pub async fn get_jwks(&self) -> Result<Jwks, DatabaseError> {
        self.sso_db.get_jwks().await
    }

    /// Get JWKS with KIDs
    pub async fn get_jwks_kids(&self) -> Result<HashMap<KeyType, String>, DatabaseError> {
        self.sso_db.get_jwks_kids().await
    }

    /// Saves JWKS
    pub async fn save_jwks(&self, jwks: Jwks) -> Result<(), DatabaseError> {
        self.sso_db.save_jwks(jwks).await
    }

    /// Validates redirect URI from authentication endpoint
    pub async fn validate_redirect_url_auth(
        &self,
        client: &ClientModel,
    ) -> Result<(), DatabaseError> {
        // gets redirection URL used at /authorise endpoint
        let saved_uri = self.sso_db.get_redirect(client).await?;
        match saved_uri {
            Some(uri) => {
                // if match the current value, return Ok
                if uri == client.redirect_uri {
                    return Ok(());
                }
            }
            None => return Err(DatabaseError::NotFound("URI".to_string())),
        }
        Err(DatabaseError::NotFound("URI".to_string()))
    }

    /// Saves authorisation code
    pub async fn save_auth_code(
        &self,
        auth_code: &String,
        consent_id: Uuid,
    ) -> Result<(), DatabaseError> {
        self.sso_db.save_auth_code(auth_code, consent_id).await
    }

    /// Gets consent if exists
    pub async fn get_consent_if_exists(&self, user_id: &Uuid, client_id: &Uuid) -> Option<Uuid> {
        self.sql_db.get_consent_if_exists(user_id, client_id).await
    }

    /// Gets tokens associated with consent
    pub async fn get_tokens(&self, consent_id: &Uuid) -> Result<Option<(String, String)>, DatabaseError> {
        self.sql_db.get_tokens(consent_id).await
    }

    /// Get consents for user
    pub async fn get_full_consents_for(&self, user_id: &Uuid) -> Result<Vec<ConsentFull>, DatabaseError> {
        self.sql_db.get_full_consents_for(user_id).await
    }

    /// Validates authorisation code
    pub async fn validate_auth_code(
        &self,
        client_id: &Uuid,
        code: &String,
    ) -> Result<Uuid, DatabaseError> {
        // check if authorisation code was already used, if so delete all tokens
        if let Some(consent_id) = self.sso_db.used_credentials(code).await? {
            let consent_uuid = Uuid::from_str(&consent_id)?;
            self.sql_db.revoke_tokens(&consent_uuid).await?;
            return Err(DatabaseError::NotFound("UUID".to_string()));
        }
        // gets saved consent id associated with authorization code
        let saved_consent_id = self.sso_db.get_auth_code(&code).await?;
        // check if client matches RP from consent
        let consent_uuid = Uuid::from_str(&saved_consent_id)?;
        if self
            .sql_db
            .check_consent_exists(client_id, &consent_uuid)
            .await?
        {
            return Ok(consent_uuid);
        }
        Err(DatabaseError::NotFound("UUID".to_string()))
    }

    /// Gets nonce value
    pub async fn get_nonce(&self, client: &ClientModel) -> Result<Option<String>, DatabaseError> {
        self.sso_db.get_nonce(client).await
    }

    /// Gets PKCE
    pub async fn get_pkce(&self, client: &ClientModel) -> Result<PKCE, DatabaseError> {
        self.sso_db.get_pkce(&client).await
    }

    /// Gets indicator if openid scope was requested
    pub async fn has_open_id(&self, client: &ClientModel) -> Result<bool, DatabaseError> {
        self.sso_db.is_in_openid(client).await
    }

    /// Gets scope associated with OpenID
    pub async fn get_oidc_requested_scopes(
        &self,
        client: &Client,
    ) -> Result<HashSet<ScopeType>, DatabaseError> {
        self.sso_db.get_scopes(client).await
    }

    /// Gets encrypted symmetric key associated with consent
    pub async fn get_consent_key(&self, consent_id: &Uuid) -> Result<String, DatabaseError> {
        self.sql_db.get_consent_key(consent_id).await
    }

    /// Saves authorisation request
    pub async fn save_auth_request(
        &self,
        client_id: &Uuid,
        client_redirect_uri: &String,
        pkce: String,
        nonce: Option<String>,
        oidc_scope: HashSet<ScopeType>,
        is_open_id: bool,
    ) -> Result<(), DatabaseError> {
        let redirect_uri = client_redirect_uri.clone();
        // prepares information to save
        let mut params = vec![
            ("redirect_uri".to_string(), redirect_uri),
            ("pkce".to_string(), pkce),
            ("is_open_id".to_string(), is_open_id.to_string()),
        ];
        // adds nonce if exists
        if let Some(nonce_value) = nonce {
            params.push(("nonce".to_string(), nonce_value));
        }
        // adds scope if OpenID was requested
        if is_open_id {
            let scope: Vec<_> = oidc_scope.into_iter().map(|sc| sc.to_string()).collect();
            params.push(("scope".to_string(), scope.join(" ")))
        }
        self.sso_db.save_auth_req(client_id, params).await
    }

    /// Deletes after authorisation code was exchanged for token
    pub async fn delete_after_token(
        &self,
        consent_id: &Uuid,
        client: &ClientModel,
        auth_code: String,
    ) -> Result<(), DatabaseError> {
        self.sso_db.save_used_credentials(&consent_id, &auth_code).await?;
        self.sso_db.delete_all_for(client, auth_code).await
    }

    /// Gets client keys
    pub async fn get_client_keys(&self, client_id: &Uuid) -> Result<ClientKeys, DatabaseError> {
        self.sql_db.get_client_keys(client_id).await
    }

    /// Authorizes RP
    pub async fn authorise_client(
        &self,
        client_id: &Uuid,
        redirect_uri: &String,
    ) -> Result<bool, DatabaseError> {
        self.sql_db.authorise_client(client_id, redirect_uri).await
    }

    /// Gets the RP
    pub async fn get_client(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyEncrypted, DatabaseError> {
        let client = self.sql_db.get_client_partial_info(client_id).await?;
        Ok(RelyingPartyEncrypted::from(&client))
    }

    /// Get basic information about client
    pub async fn get_client_basic(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyUserBrief, DatabaseError> {
        let client = self.sql_db.get_client_partial_info(client_id).await?;
        Ok(RelyingPartyUserBrief::from(&client))
    }

    /// Validates redirection URI registered by RP
    pub async fn validate_redirect_url(&self, client: &ClientModel) -> Result<(), DatabaseError> {
        self.sql_db.validate_redirect_url(client).await
    }

    /// Gets registerted by RP scope
    pub async fn get_registered_scopes(
        &self,
        client_id: &Uuid,
    ) -> Result<Vec<RegisteredScope>, DatabaseError> {
        self.sql_db.get_registered_scopes(client_id).await
    }

    /// Gets assigned scope to the token
    pub async fn get_assigned_scopes(
        &self,
        token: &String,
    ) -> Result<Vec<ScopeType>, DatabaseError> {
        let assigned_tokens = self.sql_db.get_assigned_scopes(token).await?;
        Ok(assigned_tokens.into_iter().map(|t| ScopeType::from(&t)).collect())
    }

    /// Gets scopes granted by the user
    pub async fn get_granted_scopes(
        &self,
        consent_id: &Uuid,
    ) -> Result<Vec<AcceptedScope>, DatabaseError> {
        self.sql_db.get_granted_scopes(consent_id).await
    }

    /// Update shared claims
    pub async fn update_shared_claims(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
        scopes: UpdatedClaims,
    ) -> Result<(), DatabaseError> {
        self.sql_db
            .update_shared_claims(user_id, consent_id, scopes)
            .await
    }

    /// Save OAuth tokens
    pub async fn save_oauth_tokens(
        &self,
        consent_id: &Uuid,
        access_token: String,
        refresh_token: String,
        granted_scope: &HashSet<ScopeType>,
    ) -> Result<(), DatabaseError> {
        self.sql_db
            .save_oauth_tokens(consent_id, access_token, refresh_token, granted_scope)
            .await
    }

    /// Delete token
    pub async fn delete_token(
        &self,
        client_id: &Uuid,
        token: &String,
    ) -> Result<(), DatabaseError> {
        self.sql_db.delete_token(client_id, token).await
    }

    /// Delete OAuth tokens
    /// Before deleting, saves them in case they will be requested again
    pub async fn delete_oauth_tokens(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        let tokens = self.sql_db.get_tokens(consent_id).await?;
        if let Some((access, refresh)) = tokens {
            self.sso_db.save_used_credentials(consent_id, &access).await?;
            self.sso_db.save_used_credentials(consent_id, &refresh).await?;
        }
        self.sql_db.delete_oauth_tokens(consent_id).await
    }

    /// Introspect token
    pub async fn introspect_token(
        &self,
        client_id: &Uuid,
        token: &String,
        token_type: &Option<TokenType>,
    ) -> Result<Option<TokenInfoModel>, DatabaseError> {
        self.sql_db
            .introspect_token(client_id, token, token_type)
            .await
    }

    /// Checks if refresh token exists
    pub async fn check_refresh_token_exists(
        &self,
        client_id: &Uuid,
        token: &String,
    ) -> Result<Option<Uuid>, DatabaseError> {
        if let Some(consent_id) = self.sso_db.used_credentials(token).await? {
            let consent_uuid = Uuid::from_str(&consent_id)?;
            self.sql_db.revoke_tokens(&consent_uuid).await?;
            return Err(DatabaseError::NotFound("UUID".to_string()));
        }
        self.sql_db.check_refresh_token_exists(client_id, token).await
    }

    /// Check if access token exists
    pub async fn check_access_token_exists(
        &self,
        token: &String,
    ) -> Result<Option<Uuid>, DatabaseError> {
        self.sql_db.check_access_token_exists(token).await
    }

    /// Create new consent
    pub async fn create_consent(
        &self,
        user_id: &Uuid,
        consent: &Consent,
    ) -> Result<Uuid, DatabaseError> {
        self.sql_db.create_consent(user_id, consent).await
    }

    /// Gets consent
    pub async fn get_consent(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
    ) -> Result<ConsentFull, DatabaseError> {
        self.sql_db.get_consent(user_id, consent_id).await
    }

    /// Saves access to user's data
    pub async fn save_access(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.save_access(consent_id).await
    }

    /// Revoke consent
    pub async fn revoke_consent(
        &self,
        user_id: &Uuid,
        consent_id: Uuid,
    ) -> Result<(), DatabaseError> {
        self.sql_db.revoke_consent(user_id, consent_id).await
    }

    /// Deletes all user's consents
    pub async fn delete_consents_for(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_consents_for(user_id).await
    }

    //Update consent's expiration date
    pub async fn update_expiration(
        &self,
        user_id: Uuid,
        consent_id: Uuid,
        new_date: Date,
    ) -> Result<(), DatabaseError> {
        self.sql_db
            .update_expiration(user_id, consent_id, new_date)
            .await
    }

    /// Get all consent for user
    pub async fn get_consents_for(
        &self,
        user_id: &Uuid,
    ) -> Result<Vec<ConsentItem>, DatabaseError> {
        let consents = self.sql_db.get_consents_for(user_id).await?;
        Ok(consents
            .into_iter()
            .map(|model| ConsentItem {
                id: model.id.clone(),
                status: model.status.name.into(),
                relying_party: RelyingPartyUserBrief::from(&model.relying_party),
                created_at: model.created_at.clone(),
                expires_at: model.expire_at.clone(),
                original_profile_id: model.profile_id.clone(),
            })
            .collect())
    }

    /// Saves temporary registration until token is sent back
    pub async fn save_temporary_registration(&self, token: &String, registration: String) -> Result<(), DatabaseError> {
        self.sso_db.save_temporary_registration(token, registration).await
    }

    /// Gets ptofile ID from consent ID
    pub async fn get_profile_id_from_consent(
        &self,
        consent_id: &Uuid,
    ) -> Result<Uuid, DatabaseError> {
        self.sql_db.get_profile_id_from_consent(consent_id).await
    }

    /// Logins user
    pub async fn login_user(&self, email: &String) -> Result<LoggedUserModel, DatabaseError> {
        self.sql_db.login_user(email).await
    }

    /// Deletes all user's profiles
    pub async fn delete_all_profiles_for(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_all_profiles_for(user_id).await
    }

    /// Gets user's shared claims in specific consent
    pub async fn get_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<FlatSharedProfile, DatabaseError> {
        self.sql_db.get_shared_claims(user_id, consent_id).await
    }

    /// Checks if email is already registered
    pub async fn check_email_exists(&self, email: &String) -> Result<bool, DatabaseError> {
        self.sql_db.check_email_exists(email).await
    }

    /// Registers user
    pub async fn register_user(
        &self,
        id_token: &String,
    ) -> Result<(Uuid, String), DatabaseError> {
        // gets the temporary saved credentials
        let temporary_saved = self.sso_db.get_temporary_registered(id_token).await?;
        // convert registration data from string
        let registration = serde_json::from_str::<RegistrationCredentials>(&temporary_saved)?;
        let id = self.sql_db
            .register_user(&registration.email, &registration.master_password_hash, &registration.protected_symmetric_key)
            .await?;
        Ok((id, registration.protected_symmetric_key.clone()))
    }

    /// Deletes pofile
    pub async fn delete_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
    ) -> Result<(), DatabaseError> {
        self.sql_db.delete_profile(user_id, profile_id).await
    }

    /// Gets all profiles for user
    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, DatabaseError> {
        self.sql_db.get_profiles_for(user_id).await
    }

    // Gets specific profile
    pub async fn get_profile(
        &self,
        user_id: &Uuid,
        profile_id: &Uuid,
    ) -> Result<Profile, DatabaseError> {
        self.sql_db.get_profile(user_id, profile_id).await
    }

    /// Updates profile
    pub async fn update_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
        profile: UploadProfile,
    ) -> Result<(), DatabaseError> {
        self.sql_db
            .update_profile(user_id, profile_id, profile)
            .await
    }

    /// Creates new profile
    pub async fn create_profile(
        &self,
        user_id: &Uuid,
        profile: UploadProfile,
    ) -> Result<Uuid, DatabaseError> {
        self.sql_db.create_profile(user_id, profile).await
    }

    /// Gets all profile categories
    pub async fn get_profile_categories_for(
        &self,
        user_id: &Uuid,
    ) -> Result<Vec<ProfileCategory>, DatabaseError> {
        self.sql_db.get_profile_categories_for(user_id).await
    }

    /// Update user's credentials
    pub async fn update_credentials(
        &self,
        user_id: &Uuid,
        email: &String,
        password: String,
        key: &String,
    ) -> Result<String, DatabaseError> {
        self.sql_db
            .update_credentials(user_id, email, password, key)
            .await
    }

    /// Gets scope IDs
    pub async fn get_scope_ids(&self) -> Result<ProfileScopeIds, DatabaseError> {
        self.sql_db.get_scope_ids().await
    }

    /// Gets RP's name based on contact_email
    pub async fn check_client_email(&self, email: &String) -> Result<String, DatabaseError> {
        let model  = self.sql_db.get_client_by_email(email).await?;
        Ok(model.name.clone())
    }

    /// Gets RP's ID based on contact_email
    pub async fn get_client_id(&self, email: &String) -> Result<Uuid, DatabaseError> {
        let client  = self.sql_db.get_client_by_email(email).await?;
        Ok(client.id.clone())
    }

    /// Saves used login code
    pub async fn save_login_code(&self, email: &String, code: &String) -> Result<(), DatabaseError> {
        self.sso_db.save_login_code(email, code).await
    }

    /// Gets login code
    pub async fn get_login_code(&self, email: &String) -> Result<String, DatabaseError> {
        self.sso_db.get_login_code(email).await
    }

    /// Gets RP's credentials
    pub async fn get_client_credentials(&self, client_id: &Uuid) -> Result<ClientCredentials, DatabaseError> {
        self.sql_db.get_client_credentials(client_id).await
    }

    /// Deletes RP
    pub async fn delete_client(&self, client_id: &Uuid) -> Result<(), DatabaseError> {
        self.sql_db.delete_client(client_id).await
    }

    /// Registered new URLs
    pub async fn registered_urls(&self, client_id: &Uuid) -> Result<Vec<String>, DatabaseError> {
        self.sql_db.registered_urls(client_id).await
    }

    /// Deletes RP's scopes
    pub async fn delete_client_scopes(&self, client_id: &Uuid, scope_ids: Vec<i32>) -> Result<(), DatabaseError> {
        self.sql_db.delete_client_scopes(client_id, scope_ids).await
    }

    /// Updates RP scopes
    pub async fn update_client_scopes(&self, client_id: &Uuid, new: Vec<RequestedScope>, modified: Vec<RequestedScope>) -> Result<(), DatabaseError> {
        self.sql_db.update_client_scopes(client_id, new, modified).await
    }

    /// Gets RP's redirect URIs
    pub async fn get_client_redirects(&self, client_id: &Uuid) -> Result<Vec<String>, DatabaseError> {
        self.sql_db.registered_urls(client_id).await
    }

    /// Updates RP redirect URIs
    pub async fn update_redirects(&self, client_id: &Uuid, new_redirects: Vec<String>,
                                  to_delete: Vec<String>) -> Result<(), DatabaseError> {
        self.sql_db.update_redirects(client_id, new_redirects, to_delete).await
    }

    /// Update client authentication methods and public key
    pub async fn update_client_auth(&self, client_id: &Uuid, key: String, auth_method: OIDCAuthMethod) -> Result<(), DatabaseError> {
        self.sql_db.update_client_auth(client_id, key, OidcAuthMethod::from(&auth_method)).await
    }

    /// Gets RP's contact email
    pub async fn update_contact_email(&self, client_id: &Uuid, email: &String) -> Result<String, DatabaseError> {
        self.sql_db.update_contact_email(client_id, email).await
    }

    /// Registers RP
    pub async fn register_client(&self, code: &String) -> Result<Uuid, DatabaseError> {
        let saved = self.sso_db.get_temporary_registered(code).await?;
        let client: NewClient = serde_json::from_str(&saved)?;
        self.sql_db.register_client(client).await
    }
}
