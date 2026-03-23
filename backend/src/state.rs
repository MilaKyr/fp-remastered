use std::fmt::Debug;
use crate::crypto::Crypto;
use crate::data_models::relying_party::RelyingPartyEncrypted;
use crate::data_models::requsts::AuthGetRequest;
use crate::data_models::scope::ScopeType;
use crate::data_models::user::{LoggedUserResponse, PartialUserUpload};
use crate::data_models::{AcceptedScope, ActiveIntrospectResponse, Client, Consent, ConsentFull, ConsentItem, ExpireAfter, IdToken, IntrospectResponse, LoginHistory, LoginSettings, Otp, OtpEnabled, OtpVerification, Profile, ProfileCategory, ProfileScopeIds, RegisteredScope, RelyingPartyUserBrief, RequestedScope, UpdatedClaims, TokenResponse, TokenType, UploadProfile, User, UserInfoResponse, FlatSharedProfile, DataType, RequestedData, AllData, FlatProfile, GdprProfile};
use crate::database::postgres::partial_models::ClientKeys;
use crate::database::{Database};
use crate::errors::{DatabaseError, RequestError, SSOError, StateError, TokenError};
use crate::jwt::Jwt;
use crate::routes::{LoginCredentials, RegistrationCredentials, UploadForm};
use jwk_kit::jwk::Jwks;
use sea_orm::DatabaseConnection;
use std::collections::HashSet;
use std::env::current_dir;
use std::{env, fs};
use std::path::PathBuf;
use time::OffsetDateTime;
use totp_rs::{Algorithm, Secret, TOTP};
use url::Url;
use uuid::Uuid;
use crate::configuration::Settings;
use crate::data_models::business::{AboutClient, AuthSettings, ClientCredentials, ClientEmail, ClientLogin, NewClient, UpdateEmail, VerificationStatus};
use crate::smtp::SMTP;
use crate::utils::{find_modified_scope, find_new, find_new_scope};


/**
Main application state that handles communication between different structure like
Database, SMTP, JWT and Crypto
*/
#[cfg(not(tarpaulin_include))]
#[derive(Debug, Clone)]
pub struct AppState {
    db: Database,
    send_email: bool,
    pub config: Settings,
}

impl AppState {
    /// Creates new App State
    /// * `conn` connection to SQL database
    /// * `redis_config` connection to Redis
    /// * `config` - application settings
    /// * `send_email` indicator if to sent email (for testing)
    pub fn new(conn: DatabaseConnection, config: Settings,  redis_config: redis::Client, send_email: bool) -> Self {
        Self {
            db: Database::new(conn, redis_config),
            send_email,
            config
        }
    }

    /// Generated and saves JWKS
    pub async fn generate_and_save_jwks(&self) -> Result<(), StateError> {
        let jwks = Jwt::generate_keys()?;
        self.db.save_jwks(jwks).await.map_err(StateError::from)
    }

    /// Validates RP's redirect URI in the database
    pub async fn validate_client_uri(&self, client: &Client) -> Result<(), StateError> {
        self.db
            .validate_redirect_url(client)
            .await
            .map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidClient)))
    }

    /// Validates code in the database
    pub async fn validate_code(&self, client_id: &Uuid, code: &String) -> Result<Uuid, StateError> {
        self.db
            .validate_auth_code(client_id, code)
            .await
            .map_err(StateError::from)
    }

    /// Gets client keys from database
    pub async fn get_client_keys(&self, client_id: &Uuid) -> Result<ClientKeys, StateError> {
        self.db
            .get_client_keys(client_id)
            .await
            .map_err(|err| StateError::DatabaseError(err))
    }

    /// Checks if RP is authorised
    pub async fn authorised_client(
        &self,
        client_id: &Uuid,
        redirect_uri: &String,
    ) -> Result<bool, StateError> {
        self.db
            .authorise_client(client_id, redirect_uri)
            .await
            .map_err(|err| StateError::DatabaseError(err))
    }

    /// SAves authorise request into the database
    /// and generates authorisation code
    pub async fn save_auth_request(&self, auth_request: &AuthGetRequest) -> Result<String, StateError> {
        let value = serde_json::to_string(&auth_request.pkce)?;
        let auth_code = Crypto::generate_auth_code();
        self.db
            .save_auth_request(
                &auth_request.client_id,
                &auth_request.redirect_uri,
                value,
                auth_request.nonce.clone(),
                auth_request.oidc_scope(),
                auth_request.is_openid()
            )
            .await?;
        Ok(auth_code)
    }

    /// Validates if redirect URI from token endpoint matches the one
    /// from authorise endpoint
    pub async fn validate_redirect_uri_from_auth(&self, client: &Client) -> Result<(), StateError> {
        self.db
            .validate_redirect_url_auth(&client)
            .await
            .map_err(StateError::from)
    }

    /// Gets JWKS from the database
    pub async fn get_jwks(&self) -> Result<Jwks, StateError> {
        self.db.get_jwks().await.map_err(StateError::from)
    }

    /// Creates authorisation code and saves into database
    pub async fn get_auth_code(&self, consent_id: Uuid) -> Result<String, StateError> {
        let auth_code = Crypto::generate_auth_code();
        self.db
            .save_auth_code(&auth_code, consent_id)
            .await
            .map_err(StateError::from)?;
        Ok(auth_code)
    }

    /// Cleans after authorisation code was exchanged for tokens
    pub async fn delete_after_token(
        &self,
        consent_id: &Uuid,
        client: &Client,
        auth_code: String,
    ) -> Result<(), StateError> {
        self.db
            .delete_after_token(consent_id, client, auth_code)
            .await
            .map_err(StateError::from)
    }

    /// Gets RP
    pub async fn get_client(&self, client_id: &Uuid) -> Result<RelyingPartyEncrypted, StateError> {
        self.db
            .get_client(client_id)
            .await
            .map_err(StateError::from)
    }

    /// Gets RP's basic information
    pub async fn get_client_basic(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyUserBrief, StateError> {
        self.db
            .get_client_basic(client_id)
            .await
            .map_err(StateError::from)
    }

    /// Creates new consent and sends email notification to the user's address
    pub async fn create_consent(
        &self,
        user_id: &Uuid,
        consent: &Consent,
    ) -> Result<Uuid, StateError> {
        let id = self.db
            .create_consent(user_id, consent)
            .await?;
        if self.send_email {
            let rp = self.db.get_client(&consent.rp_id).await?;
            let user = self.db.get_user(user_id).await?;
            let user_name = self.get_user_name(&user).await?;
            SMTP::new_consent_email(&user.email, &rp.name, &user_name, &self.config.email_service).await?;
        }
        Ok(id)
    }

    /// Logins user
    pub async fn login_user(
        &self,
        credentials: &LoginCredentials,
        user_agent: String,
    ) -> Result<LoggedUserResponse, StateError> {
        // if it is registration confirmation, register user
        if let Some(id_token) = credentials.id_token.as_ref() {
            let (id, key) = self.db.register_user(id_token).await?;
            return Ok(LoggedUserResponse {
                id: id.clone(),
                key,
                otp_enabled: false,
            });
        }
        // otherwise compare the store master password hash to the sent
        let logged_user = self
            .db
            .login_user(&credentials.email)
            .await
            .map_err(|err| StateError::DatabaseError(err))?;
        Crypto::verify_password(
            &logged_user.password,
            credentials.master_password_hash.as_bytes(),
        )?;
        let now = OffsetDateTime::now_utc();
        // update last authentication time
        self.db.set_last_auth(&logged_user.id, now).await?;
        // save login history if enabled
        self.db
            .try_record_login_history(&logged_user.id, now, user_agent)
            .await?;
        let enabled_otp = self.db.enabled_otp(&logged_user.id).await?;
        Ok(LoggedUserResponse {
            id: logged_user.id.clone(),
            key: logged_user.key.clone(),
            otp_enabled: enabled_otp,
        })
    }
    /// Register User
    pub async fn register(
        &self,
        registration: RegistrationCredentials,
    ) -> Result<(), StateError> {
        if self.db.check_email_exists(&registration.email).await? {
            return Err(StateError::Request(RequestError::UserAlreadyRegistered));
        }
        let password = Crypto::hash_password(registration.master_password_hash.as_bytes())?;
        let id_token = Crypto::generate_token(150);
        let registration_encoded = RegistrationCredentials {
            email: registration.email.clone(),
            master_password_hash: password,
            protected_symmetric_key: registration.protected_symmetric_key.clone(),
        };
        let to_save = serde_json::to_string(&registration_encoded)?;
        self.db.save_temporary_registration(&id_token, to_save).await?;
        if self.send_email {
            SMTP::welcome_email(&registration.email, &id_token, &self.config.email_service).await?;
        }
        Ok(())
    }

    /// Creates ID token
    pub async fn create_oidc_token(
        &self,
        client: &Client,
        scopes: &Vec<AcceptedScope>,
        consent_id: &Uuid,
        access_token: &String,
    ) -> Result<String, StateError> {
        let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
        // create user's `sub` claim by hashing profile ID with consent ID
        let sub = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let last_auth = self.db.get_last_auth(&consent_id).await?;
        let mut id_token = IdToken::new_with_scope(scopes, &self.config.sso)?;
        id_token.sub = sub;
        id_token.aud = client.id.to_string();
        id_token.nonce = self.db.get_nonce(&client).await?;
        id_token.auth_time = last_auth.assume_utc().unix_timestamp();
        id_token.at_hash = Some(Crypto::at_hash(access_token));
        let kids = self.db.get_jwks_kids().await?;
        let encoded_token = Jwt::encode(&id_token, kids)?;
        Ok(encoded_token)
    }

    /// Validate PKCE
    pub async fn validate_pkce(
        &self,
        client: &Client,
        code_verifier: &String,
    ) -> Result<(), StateError> {
        let pkce = self.db.get_pkce(client).await?;
        pkce.verify(code_verifier)
            .map_err(|err| StateError::Request(RequestError::Sso(err)))
    }

    /// Creates ID token if requested
    pub async fn create_id_token_if_requested(
        &self,
        client: &Client,
        consent_id: &Uuid,
        scopes: &Vec<AcceptedScope>,
        access_token: &String,
    ) -> Result<Option<String>, StateError> {
        if self.db.has_open_id(&client).await? {
            return Ok(self
                .create_oidc_token(&client, scopes, consent_id, access_token)
                .await
                .ok());
        }
        Ok(None)
    }

    /// Get consent if exists between user and RP
    pub async fn get_consent_if_exists(&self, user_id: &Uuid, client_id: &Uuid) -> Option<Uuid> {
        self.db.get_consent_if_exists(user_id, client_id).await
    }

    /// Get tokens associated with consent ID and RP ID
    pub async fn get_tokens(
        &self,
        client: &Client,
        consent_id: &Uuid,
    ) -> Result<TokenResponse, StateError> {
        // get consent key
        let consent_key = self.db.get_consent_key(consent_id).await?;
        let mut tokens_exist = true;
        // check if current tokens are still valid, if not generate new
        let (access_token, refresh_token) = self.db.get_tokens(consent_id).await?.unwrap_or_else(|| {
            tokens_exist = false;
            (Crypto::generate_token(64), Crypto::generate_token(64))
        });
        // check granted scope and match them to the accepted
        let granted_scope = self.match_scopes(&consent_id, &HashSet::new()).await?;
        let requested_oidc_scope = self.db.get_oidc_requested_scopes(client).await?;
        let granted_oidc_scope = self
            .match_scopes(&consent_id, &requested_oidc_scope)
            .await?;
        let granted_scope_type = granted_scope
            .iter()
            .map(|asc| asc.scope_type)
            .collect::<HashSet<ScopeType>>();
        if !tokens_exist {
            self.db
                .save_oauth_tokens(
                    &consent_id,
                    access_token.clone(),
                    refresh_token.clone(),
                    &granted_scope_type,
                )
                .await?;
        }

        let oidc_token = self
            .create_id_token_if_requested(client, consent_id, &granted_oidc_scope, &access_token)
            .await?;
        Ok(TokenResponse::new(
            access_token,
            refresh_token,
            granted_scope,
            granted_oidc_scope,
            oidc_token,
            consent_key,
        ))
    }

    /// Gets user
    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, StateError> {
        self.db.get_user(user_id).await.map_err(StateError::from)
    }

    /// Update suer in the database
    pub async fn update_user_partially(
        &self,
        user_id: &Uuid,
        partial_update: PartialUserUpload,
    ) -> Result<(), StateError> {
        self.db
            .update_user_partially(user_id, partial_update)
            .await
            .map_err(StateError::from)
    }

    /// Deletes user
    pub async fn delete_user(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_user(user_id).await.map_err(StateError::from)
    }

    /// Get all user's profiles
    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<FlatProfile>, StateError> {
        let profiles = self.db
            .get_profiles_for(user_id)
            .await?;
        let mut flat_profiles = vec![];
        for profile in profiles.into_iter() {
            if let Ok(flat_profile) = FlatProfile::try_from(profile) {
                flat_profiles.push(flat_profile);
            }
        }
        Ok(flat_profiles)
    }

    /// Generates OTP
    pub async fn generate_otp(&self, user_id: &Uuid) -> Result<Otp, StateError> {
        let user = self.db.get_user(user_id).await?;
        // creates TOTP with SHA1 and user's email
        let totp = TOTP::new(
            Algorithm::SHA1,
            6,
            1,
            30,
            Crypto::get_secret()?,
            Some("Noone".to_string()),
            user.email.to_string(),
        )?;
        let secret = totp.get_secret_base32();
        // save secret into database
        self.db.save_otp_secret(user_id, &secret).await?;
        Ok(Otp::new(secret, totp.get_url()))
    }

    /// Validate OTP code
    pub async fn validate_otp(
        &self,
        user_id: &Uuid,
        verification: OtpVerification,
    ) -> Result<(), StateError> {
        let saved_secret = self.db.get_otp_secret(&user_id).await?;
        let totp = TOTP::new(
            Algorithm::SHA1,
            6,
            1,
            30,
            Secret::Encoded(saved_secret).to_bytes()?,
            Some("Noone".to_string()),
            user_id.to_string(),
        )?;

        let is_valid = totp.check_current(&verification.token)?;
        if !is_valid {
            return Err(StateError::OtpFailed);
        }
        Ok(())
    }

    /// Verify if OTP set-up was successful
    pub async fn verify_otp(
        &self,
        user_id: &Uuid,
        verification: OtpVerification,
    ) -> Result<Vec<String>, StateError> {
        self.validate_otp(user_id, verification).await?;
        self.db.enable_otp(user_id).await?;
        let security_codes = self.generate_security_codes();
        self.db
            .save_security_codes(user_id, &security_codes)
            .await?;
        Ok(security_codes)
    }

    /// Generate recovery code for 2FA
    pub fn generate_security_codes(&self) -> Vec<String> {
        let mut security_codes = vec![];
        for _ in 0..10 {
            let code = Crypto::generate_token(5);
            security_codes.push(code);
        }
        security_codes
    }

    /// Validate if security (recovery) code is valid
    pub async fn validate_security_code(
        &self,
        user_id: &Uuid,
        verification: OtpVerification,
    ) -> Result<(), StateError> {
        if let Err(err) = self
            .db
            .use_security_code(user_id, &verification.token)
            .await
        {
            return match err {
                DatabaseError::NotFound(_) => Err(StateError::OtpFailed),
                _ => Err(StateError::DatabaseError(err)),
            };
        };
        Ok(())
    }

    /// Verifies if OTP is enabled
    pub async fn enabled_otp(&self, user_id: &Uuid) -> Result<OtpEnabled, StateError> {
        let on = self.db.enabled_otp(user_id).await?;
        Ok(OtpEnabled { on })
    }

    /// Disables OTP
    pub async fn disable_otp(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.disable_otp(user_id).await.map_err(StateError::from)
    }

    /// Gets profile
    pub async fn get_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
    ) -> Result<Profile, StateError> {
        self.db
            .get_profile(user_id, &profile_id)
            .await
            .map_err(StateError::from)
    }

    /// Updates profile
    pub async fn update_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
        profile: UploadProfile,
    ) -> Result<(), StateError> {
        self.db
            .update_profile(user_id, profile_id, profile)
            .await
            .map_err(StateError::from)
    }

    /// Deletes profile
    pub async fn delete_profile(&self, user_id: &Uuid, profile_id: Uuid) -> Result<(), StateError> {
        self.db
            .delete_profile(user_id, profile_id)
            .await
            .map_err(StateError::from)
    }

    /// Deletes all user's profiles
    pub async fn delete_profiles(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db
            .delete_all_profiles_for(user_id)
            .await
            .map_err(StateError::from)
    }

    /// Creates new profile
    pub async fn create_profile(
        &self,
        user_id: &Uuid,
        profile: UploadProfile,
    ) -> Result<Uuid, StateError> {
        self.db
            .create_profile(user_id, profile)
            .await
            .map_err(StateError::from)
    }

    /// Gets consent information
    pub async fn get_consent(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
    ) -> Result<ConsentFull, StateError> {
        self.db
            .get_consent(user_id, consent_id)
            .await
            .map_err(StateError::from)
    }

    /// Gets user's name to use in email notifications
    pub async fn get_user_name(&self, user: &User) -> Result<String, StateError> {
        if user.name.is_some() && user.name != Some("".to_string()) {
            return Ok(user.name.clone().unwrap());
        }
        if user.username.is_some() && user.name != Some("".to_string()) {
            return Ok(user.username.clone().unwrap());
        }
        let user_email = user.email.clone();
        Ok(user_email.split_terminator("@").next().unwrap_or("🥸").to_string())
    }

    /// Update user's credentials
    pub async fn update_credentials(
        &self,
        user_id: &Uuid,
        credentials: RegistrationCredentials,
    ) -> Result<(), StateError> {
        // has password
        let password = Crypto::hash_password(credentials.master_password_hash.as_bytes())?;
        let old_email = self.db
            .update_credentials(
                user_id,
                &credentials.email,
                password,
                &credentials.protected_symmetric_key,
            )
            .await?;
        // updated was email, send email notification on old email address
        if old_email != credentials.email && self.send_email {
            let user = self.db.get_user(user_id).await?;
            let user_name = self.get_user_name(&user).await?;
            SMTP::email_change(&old_email, &user_name, &credentials.email, &self.config.email_service).await?;
        }
        Ok(())
    }

    /// Revoke consent
    pub async fn revoke_consent(&self, user_id: &Uuid, consent_id: Uuid) -> Result<(), StateError> {
        self.db
            .revoke_consent(user_id, consent_id)
            .await
            .map_err(StateError::from)
    }

    /// Change consent's expiration
    pub async fn change_expiration(
        &self,
        user_id: Uuid,
        consent_id: Uuid,
        expire_after: ExpireAfter,
    ) -> Result<(), StateError> {
        self.db
            .update_expiration(user_id, consent_id, expire_after.new_date)
            .await
            .map_err(StateError::from)
    }

    /// Update shared claims
    pub async fn update_shared_claims(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
        claims: UpdatedClaims,
    ) -> Result<(), StateError> {
        self.db
            .update_shared_claims(user_id, consent_id, claims)
            .await
            .map_err(StateError::from)
    }

    /// Get all user's consents
    pub async fn get_consents_for(&self, user_id: &Uuid) -> Result<Vec<ConsentItem>, StateError> {
        self.db
            .get_consents_for(user_id)
            .await
            .map_err(StateError::from)
    }

    /// Get scope IDs
    pub async fn get_claim_ids(&self) -> Result<ProfileScopeIds, StateError> {
        self.db.get_scope_ids().await.map_err(StateError::from)
    }

    /// Delete all consents
    pub async fn delete_consents(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db
            .delete_consents_for(user_id)
            .await
            .map_err(StateError::from)
    }

    /// Get user information consented by user with the access token
    pub async fn get_user_info(
        &self,
        access_token: String,
    ) -> Result<UserInfoResponse, StateError> {
        let consent_id = self
            .db
            .check_access_token_exists(&access_token)
            .await?
            .ok_or(RequestError::Sso(SSOError::InvalidGrant))?;
        let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
        let user_id = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let assigned_scope = self.db.get_assigned_scopes(&access_token).await?;
        let scopes = self
            .match_scopes(&consent_id, &assigned_scope.into_iter().collect())
            .await?;
        self.save_access(&consent_id).await?;
        Ok(UserInfoResponse::new(user_id, &scopes))
    }

    /// Save RP's data access
    pub async fn save_access(&self, consent_id: &Uuid) -> Result<(), StateError> {
        self.db
            .save_access(&consent_id)
            .await.map_err(StateError::from)
    }

    /// Delete token
    pub async fn delete_token(&self, client_id: &Uuid, token: &String) -> Result<(), StateError> {
        self.db
            .delete_token(client_id, &token)
            .await
            .map_err(StateError::from)
    }

    /// Introspect token
    pub async fn introspect_token(
        &self,
        client_id: &Uuid,
        token: &String,
        token_type: &Option<TokenType>,
        iss: String,
    ) -> Result<IntrospectResponse, StateError> {
        match self.db.introspect_token(client_id, token, token_type).await? {
            // if token is not found, return `token inactive` information
            None => Ok(IntrospectResponse::inactive()),
            Some(token_info) => {
                let sub = Crypto::hash_user_id(
                    token_info.consent.profile_id.as_bytes(),
                    &token_info.consent.id.to_string(),
                )?;
                let assigned_scopes = self.db.get_assigned_scopes(token).await?;
                let assigned_scope_s: Vec<_> =
                    assigned_scopes.into_iter().map(|s| s.to_string()).collect();
                Ok(IntrospectResponse::Active(ActiveIntrospectResponse {
                    active: true,
                    client_id: token_info.consent.rp_id.clone(),
                    token_type: token_info.token.name.into(),
                    exp: token_info.expire_at.clone(),
                    iat: token_info.created_at.clone(),
                    scope: assigned_scope_s.join(" "),
                    sub,
                    aud: token_info.consent.rp_id.to_string(),
                    iss,
                    jti: token_info.id.clone(),
                }))
            }
        }
    }

    /// Validate token
    pub async fn validate_token(
        &self,
        client_id: &Uuid,
        token: &String,
    ) -> Result<Uuid, TokenError> {
        let refresh_token_op = self
            .db
            .check_refresh_token_exists(client_id, token)
            .await
            .map_err(|_| TokenError::ServerError)?;
        match refresh_token_op {
            Some(consent_id) => Ok(consent_id),
            None => Err(TokenError::InvalidGrant),
        }
    }

    /// Match registered scopes to accepted by the user and requested by RP
    pub async fn match_scopes(
        &self,
        consent_id: &Uuid,
        requested_scopes: &HashSet<ScopeType>,
    ) -> Result<Vec<AcceptedScope>, StateError> {
        let accepted_scopes = self.db.get_granted_scopes(&consent_id).await?;
        let requested_scope_empty = requested_scopes.is_empty();
        let mut allowed_scopes = vec![];
        for scope in accepted_scopes.into_iter() {
            // if requested scope is empty, them check only registered
            if requested_scope_empty || requested_scopes.contains(&scope.scope_type) {
                allowed_scopes.push(scope);
            }
        }
        Ok(allowed_scopes)
    }

    /// Match requested scipe with registered
    pub async fn match_requested_with_registered(
        &self,
        client_id: &Uuid,
        full_requested_scopes: HashSet<ScopeType>,
    ) -> Result<Vec<RegisteredScope>, StateError> {
        let registered = self.db.get_registered_scopes(client_id).await?;
        let mut scopes = vec![];
        for saved_scope in registered.into_iter() {
            if full_requested_scopes.contains(&saved_scope.scope_type) {
                scopes.push(saved_scope);
            }
        }
        Ok(scopes)
    }

    /// Return consent key used to encrypt data
    pub async fn get_consent_key(&self, consent_id: &Uuid) -> Result<String, StateError> {
        self.db
            .get_consent_key(consent_id)
            .await
            .map_err(StateError::from)
    }

    /// Renew tokens
    pub async fn renew_tokens(
        &self,
        consent_id: Uuid,
        requested_scopes: &HashSet<ScopeType>,
        key: String,
    ) -> Result<TokenResponse, StateError> {
        // delete old OAuth tokens
        self.db.delete_oauth_tokens(&consent_id).await?;
        // create new
        let access_token = Crypto::generate_token(64);
        let refresh_token = Crypto::generate_token(64);
        // get scope associated with the old token, check if some tokens were dropped for current tokens
        // if more scope was requested, it will be filtered out here
        let scopes = self.match_scopes(&consent_id, requested_scopes).await?;
        let scope_types = scopes
            .iter()
            .map(|asc| asc.scope_type)
            .collect::<HashSet<ScopeType>>();
        self.db
            .save_oauth_tokens(
                &consent_id,
                access_token.clone(),
                refresh_token.clone(),
                &scope_types,
            )
            .await?;
        Ok(TokenResponse::new(
            access_token,
            refresh_token,
            scopes,
            vec![],
            None,
            key,
        ))
    }

    /// Get shared claims
    pub async fn get_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<FlatSharedProfile, StateError> {
        self.db.get_shared_claims(user_id, consent_id).await.map_err(StateError::from)
    }

    /// Gets all available user's categories
    pub async fn get_categories_for(&self, user_id: &Uuid) -> Result<Vec<String>, StateError> {
        let mut result: Vec<_> = ProfileCategory::predefined()
            .into_iter()
            .map(|pr| pr.to_string())
            .collect();
        let user_specific = self.db.get_profile_categories_for(user_id).await?;
        for user_cat in user_specific.into_iter() {
            if let ProfileCategory::Other(_) = &user_cat {
                result.push(user_cat.to_string());
            }
        }
        Ok(result)
    }

    /// Updates login history settings
    pub async fn set_login(
        &self,
        user_id: &Uuid,
        settings: LoginSettings,
    ) -> Result<(), StateError> {
        self.db
            .set_login(user_id, settings.on)
            .await
            .map_err(StateError::from)
    }

    /// Gets login history settings
    pub async fn get_login_history(&self, user_id: &Uuid) -> Result<LoginHistory, StateError> {
        self.db
            .get_login_history(user_id)
            .await
            .map_err(StateError::from)
    }

    /// Checks if user exists in the database
    pub async fn use_exists(&self, user_id: &Uuid) -> Result<bool, StateError> {
        self.db.verify_user(user_id).await.map_err(StateError::from)
    }

    /// Checks if RP exists in the database
    pub async fn client_exists(&self, client_id: &Uuid) -> Result<(), StateError> {
        let _ = self.db.get_client(client_id).await?;
        Ok(())
    }

    /// Pre-login RP, send code to email
    pub async fn check_client_email(&self, client_email: ClientEmail) -> Result<(), StateError> {
        let name = self.db.check_client_email(&client_email.email).await?;
        // for demonstration purposes, example RP Snoop Corp has a determinitisc code
        let code = match &*name {
            "Snoop Corp" => env::var("SNOOP_CODE")?,
            _ => Crypto::generate_login_code()
        };
        if self.send_email {
            SMTP::business_login(&client_email.email, &code, &self.config.email_service).await?;
        }
        let hash = Crypto::hash_password(code.as_bytes())?;
        self.db.save_login_code(&client_email.email, &hash).await?;
        Ok(())
    }

    /// Login RP with code from email
    pub async fn login_client(&self, client: ClientLogin) -> Result<Uuid, StateError> {
        let saved_code = self.db.get_login_code(&client.email).await?;
        Crypto::verify_password(&saved_code, client.code.as_bytes())?;
        let client_id = self.db.get_client_id(&client.email).await?;
        Ok(client_id)

    }

    /// Gets information about client
    pub async fn about_client(&self, client_id: &Uuid) -> Result<AboutClient, StateError> {
         let client = self.db.get_client(client_id).await.map_err(StateError::from)?;
        Ok(AboutClient {
            logo: client.logo.clone(),
            name: client.name.clone(),
            id: client_id.clone(),
        })
    }

    /// Gets RP's credentials information
    pub async fn get_client_auth_info(&self, client_id: &Uuid) -> Result<ClientCredentials, StateError> {
        let credentials = self.db.get_client_credentials(client_id).await?;
        Ok(ClientCredentials::from(credentials))
    }

    /// Gets RP's email
    pub async fn get_client_email(&self, client_id: &Uuid) -> Result<String, StateError> {
        let credentials = self.db.get_client_credentials(client_id).await?;
        Ok(credentials.contact_email.clone())
    }

    /// Gets registered scope associated with RP
    pub async fn registered_scopes(&self, client_id: &Uuid) -> Result<Vec<RegisteredScope>, StateError> {
        self.db.get_registered_scopes(client_id).await.map_err(StateError::from)
    }

    /// Gets registered URLs associated with RP
    pub async fn registered_urls(&self, client_id: &Uuid) -> Result<Vec<String>, StateError> {
        self.db.registered_urls(client_id).await.map_err(StateError::from)
    }

    /// Deletes RP
    pub async fn delete_client(&self, client_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_client(client_id).await.map_err(StateError::from)
    }

    /// Registeres new scope
    pub async fn register_scopes(&self, client_id: &Uuid, scopes: Vec<RequestedScope>) -> Result<VerificationStatus, StateError> {
        let registered = self.db.get_registered_scopes(client_id).await?;
        // new scopes to add
        let new = find_new_scope(&scopes, &registered);
        // find scope to delete
        let delete = find_new_scope(&registered, &scopes);
        // find modified scopes
        let modified = find_modified_scope(&scopes, &registered);
        let current_status = self.db.get_client_credentials(client_id).await?;
        // if nothing changes, return the current verification status
        if new.is_empty() && delete.is_empty() && modified.is_empty() {
            return Ok(VerificationStatus::from(&current_status.verification_status.name));
        }
        // delete scopes
        self.db.delete_client_scopes(client_id,
                                     delete.iter()
                                         .map(|s| s.scope_type_id.clone())
                                         .collect()).await?;

        // if new scopes were requested or some were modified, change verification state to InReview
        if !new.is_empty() || !modified.is_empty() {
            self.db.update_client_scopes(client_id, new, modified).await?;
            return Ok(VerificationStatus::InReview)
        }
        Ok(VerificationStatus::from(&current_status.verification_status.name))
    }

    /// Update RP's authentication method or public key
    pub async fn update_client_auth(&self, client_id: &Uuid, settings: AuthSettings) -> Result<(), StateError> {
        self.update_redirects(client_id, settings.redirects).await?;
        self.db.update_client_auth(client_id, settings.key, settings.auth_method).await?;
        Ok(())
    }

    /// Updates RP's redirect URLs
    pub async fn update_redirects(&self, client_id: &Uuid, redirects: Vec<Url>) -> Result<(), StateError> {
        let saved_redirects = self.db.get_client_redirects(client_id).await?;
        let redirects: Vec<_> = redirects.into_iter().map(|v| v.to_string()).collect();
        let new_redirects = find_new(&redirects, &saved_redirects);
        let delete_redirects = find_new(&saved_redirects, &redirects);
        self.db.update_redirects(client_id, new_redirects, delete_redirects).await.map_err(StateError::from)
    }

    /// Update RP's contact email. Send notification email about the change
    pub async fn update_contact_email(&self, client_id: &Uuid, email: UpdateEmail) -> Result<(), StateError> {
        let old_email = self.db.update_contact_email(client_id, &email.email).await?;
        let client = self.db.get_client(client_id).await?;
        if self.send_email {
            SMTP::email_change(&old_email, &client.name, &email.email, &self.config.email_service).await?;
        }
        Ok(())
    }

    /// Pre-register RP and send token to contact email
    pub async fn preregister_client(&self, client: NewClient) -> Result<(), StateError> {
        match self.db.get_client_id(&client.contact_email).await {
            Ok(_) => Err(StateError::AlreadyExists),
            Err(DatabaseError::NotFound(_)) => {
                let code = Crypto::generate_token(20);
                let hash = Crypto::hash_password(&code.as_bytes())?;
                self.db.save_login_code(&client.contact_email, &hash).await?;
                let registration = serde_json::to_string(&client)?;
                if self.send_email {
                    SMTP::business_welcome(&client.contact_email, &client.name, &code, &self.config.email_service).await?;
                }
                self.db.save_temporary_registration(&client.contact_email, registration).await?;
                Ok(())
            },
            Err(e) => Err(StateError::from(e)),
        }
    }

    /// Register RP
    pub async fn register_client(&self, client: ClientLogin) -> Result<Uuid, StateError> {
        let saved_code = self.db.get_login_code(&client.email).await?;
        Crypto::verify_password(&saved_code, client.code.as_bytes())?;
        let id = self.db.register_client(&client.email).await?;
        Ok(id)
    }

    /// Save RP's documents
    pub async fn save_files(&self, client_id: &Uuid, file: UploadForm) -> Result<(), StateError> {
        let directory = self.get_directory(client_id)?.join(file.name.0);
        fs::create_dir_all(directory.clone())?;
        let full_path = directory.join(file.file.file_name.unwrap_or("tmp".to_string()));
        file.file.file.persist(full_path).map_err(|err| StateError::IOError(err.error))?;
        Ok(())
    }

    /// Get RP's directory for uploads
    pub fn get_directory(&self, client_id: &Uuid) -> Result<PathBuf, StateError> {
        let current_dir = current_dir()?;
        Ok(current_dir.join("uploads").join(format!("{client_id}")))
    }

    /// Gets all user's profile in proper format
    async fn get_gdpr_profiles(&self, user_id: &Uuid) -> Result<Vec<GdprProfile>, StateError> {
        let profiles = self.db.get_profiles_for(user_id).await?;
        let mut gdpr_profiles = vec![];
        for profile in profiles.into_iter() {
            let final_profile = GdprProfile::try_from(profile)?;
            gdpr_profiles.push(final_profile);
        }
        Ok(gdpr_profiles)
    }

    /// Constructs information about the user's data
    pub async fn get_requested_data(&self, user_id: &Uuid, data_type: DataType) -> Result<RequestedData, StateError> {
        let data = match data_type {
            // user requested all data
            DataType::All => {
                let profiles = self.get_gdpr_profiles(user_id).await?;
                let consents = self.db.get_full_consents_for(user_id).await?;
                let gdpr_consents = consents.into_iter().map(|c| c.into()).collect();
                RequestedData::All(AllData { profiles, consents: gdpr_consents })
            }
            // only profiles
            DataType::Profiles => {
                let profiles = self.get_gdpr_profiles(user_id).await?;
                RequestedData::Profiles(profiles)
            }
            // only consents
            DataType::Consents => {
                let consents = self.db.get_full_consents_for(user_id).await?;
                let gdpr_consents = consents.into_iter().map(|c| c.into()).collect();
                RequestedData::Consents(gdpr_consents)
            }
        };
        Ok(data)
    }
}
