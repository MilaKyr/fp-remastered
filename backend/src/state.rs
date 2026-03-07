use crate::crypto::Crypto;
use crate::data_models::relying_party::RelyingPartyEncrypted;
use crate::data_models::requsts::AuthGetRequest;
use crate::data_models::scope::ScopeType;
use crate::data_models::user::{LoggedUserResponse, PartialUserUpload};
use crate::data_models::{AcceptedScope, ActiveIntrospectResponse, Client, Consent, ConsentFull, ConsentItem, ExpireAfter, IdToken, IntrospectResponse, LoginHistory, LoginSettings, Otp, OtpEnabled, OtpVerification, Profile, ProfileCategory, ProfileScopeIds, RegisteredScope, RelyingPartyUserBrief, RequestedScope, UpdatedClaims, SessionSettings, TokenResponse, TokenType, UploadProfile, User, UserInfoResponse, FlatSharedProfile, DataType, RequestedData, AllData, FlatProfile, GdprProfile};
use crate::database::postgres::partial_models::ClientKeys;
use crate::database::Database;
use crate::errors::{DatabaseError, RequestError, SSOError, StateError, TokenError};
use crate::jwt::Jwt;
use crate::routes::{LoginCredentials, RegistrationCredentials, UploadForm};
use jwk_kit::jwk::Jwks;
use rand::Rng;
use sea_orm::DatabaseConnection;
use std::collections::HashSet;
use std::env::current_dir;
use std::fs;
use std::path::PathBuf;
use rand_core::SeedableRng;
use time::OffsetDateTime;
use totp_rs::{Algorithm, Secret, TOTP};
use url::Url;
use uuid::Uuid;
use crate::data_models::business::{AboutClient, AuthSettings, ClientCredentials, ClientEmail, ClientLogin, NewClient, UpdateEmail, VerificationStatus};
use crate::smtp::SMTP;
use crate::utils::{find_modified_scope, find_new, find_new_scope};

#[derive(Debug, Clone)]
pub struct AppState {
    db: Database,
}

impl AppState {
    pub fn new(conn: DatabaseConnection, redis_client: redis::Client) -> Self {
        Self {
            db: Database::new(conn, redis_client),
        }
    }

    pub async fn generate_and_save_jwks(&self) -> Result<(), StateError> {
        let jwks = Jwt::generate_keys()?;
        self.db.save_jwks(jwks).await.map_err(StateError::from)
    }

    pub async fn validate_client_uri(&self, client: &Client) -> Result<(), StateError> {
        self.db
            .validate_redirect_url(client)
            .await
            .map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidClient)))
    }

    pub async fn validate_code(&self, client_id: &Uuid, code: &String) -> Result<Uuid, StateError> {
        self.db
            .validate_auth_code(client_id, code)
            .await
            .map_err(StateError::from)
    }

    pub async fn get_client_keys(&self, client_id: &Uuid) -> Result<ClientKeys, StateError> {
        self.db
            .get_client_keys(client_id)
            .await
            .map_err(|err| StateError::DatabaseError(err))
    }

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

    pub async fn save_auth_request(&self, auth_request: &AuthGetRequest) -> Result<String, StateError> {
        let value = serde_json::to_string(&auth_request.pkce())?;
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

    pub async fn validate_redirect_uri_from_auth(&self, client: &Client) -> Result<(), StateError> {
        self.db
            .validate_redirect_url_auth(&client)
            .await
            .map_err(StateError::from)
    }

    pub async fn get_jwks(&self) -> Result<Jwks, StateError> {
        self.db.get_jwks().await.map_err(StateError::from)
    }

    pub async fn get_auth_code(&self, consent_id: Uuid) -> Result<String, StateError> {
        let auth_code = Crypto::generate_auth_code();
        self.db
            .save_auth_code(&auth_code, consent_id)
            .await
            .map_err(StateError::from)?;
        Ok(auth_code)
    }

    pub async fn delete_after_token(
        &self,
        client: &Client,
        auth_code: String,
    ) -> Result<(), StateError> {
        self.db
            .delete_after_token(client, auth_code)
            .await
            .map_err(|err| {
                println!("{err:?}");
                StateError::DatabaseError(err)
            })
    }

    pub async fn get_client(&self, client_id: &Uuid) -> Result<RelyingPartyEncrypted, StateError> {
        self.db
            .get_client(client_id)
            .await
            .map_err(StateError::from)
    }

    pub async fn get_client_basic(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyUserBrief, StateError> {
        self.db
            .get_client_basic(client_id)
            .await
            .map_err(StateError::from)
    }

    pub async fn create_consent(
        &self,
        user_id: &Uuid,
        consent: &Consent,
    ) -> Result<Uuid, StateError> {
        let id = self.db
            .create_consent(user_id, consent)
            .await?;
        let rp = self.db.get_client(&consent.rp_id).await?;
        let user = self.db.get_user(user_id).await?;
        let user_name = self.get_user_name(&user).await?;
        SMTP::new_consent_email(&user.email, &rp.name, &user_name).await?;
        Ok(id)
    }

    pub async fn login_user(
        &self,
        credentials: &LoginCredentials,
        user_agent: String,
    ) -> Result<LoggedUserResponse, StateError> {
        if let Some(id_token) = credentials.id_token.as_ref() {
            let (id, key) = self.db.register_user(id_token).await?;
            return Ok(LoggedUserResponse {
                id: id.clone(),
                key,
                otp_enabled: false,
            });
        }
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
        self.db.set_last_auth(&logged_user.id, now).await?;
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
        SMTP::welcome_email(&registration.email, &id_token).await?;
        Ok(())
    }

    pub async fn create_oidc_token(
        &self,
        client: &Client,
        scopes: &Vec<AcceptedScope>,
        consent_id: &Uuid,
        access_token: &String,
    ) -> Result<String, StateError> {
        let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
        let sub = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let last_auth = self.db.get_last_auth(&consent_id).await?;
        let mut id_token = IdToken::new_with_scope(scopes)?;
        id_token.sub = sub;
        id_token.aud = client.id.to_string();
        id_token.nonce = self.db.get_nonce(&client).await?;
        id_token.auth_time = last_auth.assume_utc().unix_timestamp();
        id_token.at_hash = Some(Crypto::at_hash(access_token));
        let kids = self.db.get_jwks_kids().await?;
        let encoded_token = Jwt::encode(&id_token, kids)?;
        Ok(encoded_token)
    }

    pub async fn validate_pkce(
        &self,
        client: &Client,
        code_verifier: &String,
    ) -> Result<(), StateError> {
        let pkce = self.db.get_pkce(client).await?;
        pkce.verify(code_verifier)
            .map_err(|err| StateError::Request(RequestError::Sso(err)))
    }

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

    pub async fn get_consent_if_exists(&self, user_id: &Uuid, client_id: &Uuid) -> Option<Uuid> {
        self.db.get_consent_if_exists(user_id, client_id).await
    }
    pub async fn get_tokens(
        &self,
        client: &Client,
        consent_id: &Uuid,
    ) -> Result<TokenResponse, StateError> {
        let consent_key = self.db.get_consent_key(consent_id).await?;
        let (access_token, refresh_token) = self.db.get_tokens(consent_id).await?.unwrap_or_else(|| {
            (Crypto::generate_token(32), Crypto::generate_token(48))
        });
        let granted_scope = self.match_scopes(&consent_id, &HashSet::new()).await?;
        let requested_oidc_scope = self.db.get_oidc_requested_scopes(client).await?;
        let granted_oidc_scope = self
            .match_scopes(&consent_id, &requested_oidc_scope)
            .await?;
        let granted_scope_type = granted_scope
            .iter()
            .map(|asc| asc.scope_type)
            .collect::<HashSet<ScopeType>>();
        self.db
            .save_oauth_tokens(
                &consent_id,
                access_token.clone(),
                refresh_token.clone(),
                &granted_scope_type,
            )
            .await?;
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

    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, StateError> {
        self.db.get_user(user_id).await.map_err(StateError::from)
    }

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
    pub async fn delete_user(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_user(user_id).await.map_err(StateError::from)
    }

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

    fn get_secret(&self) -> Result<Vec<u8>, StateError> {
        let mut rng = rand::rngs::StdRng::from_os_rng();
        let data_byte: [u8; 21] = rng.random();
        let base32_string =
            base32::encode(base32::Alphabet::Rfc4648 { padding: false }, &data_byte);
        Secret::Encoded(base32_string)
            .to_bytes()
            .map_err(StateError::from)
    }
    pub async fn generate_otp(&self, user_id: &Uuid) -> Result<Otp, StateError> {
        let user = self.db.get_user(user_id).await?;
        let totp = TOTP::new(
            Algorithm::SHA1,
            6,
            1,
            30,
            self.get_secret()?,
            Some("Noone".to_string()),
            user.email.to_string(),
        )?;
        let secret = totp.get_secret_base32();
        self.db.save_otp_secret(user_id, &secret).await?;
        Ok(Otp::new(secret, totp.get_url()))
    }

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

    pub fn generate_security_codes(&self) -> Vec<String> {
        let mut security_codes = vec![];
        for _ in 0..10 {
            let code = Crypto::generate_token(5);
            security_codes.push(code);
        }
        security_codes
    }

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

    pub async fn enabled_otp(&self, user_id: &Uuid) -> Result<OtpEnabled, StateError> {
        let on = self.db.enabled_otp(user_id).await?;
        Ok(OtpEnabled { on })
    }

    pub async fn disable_otp(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.disable_otp(user_id).await.map_err(StateError::from)
    }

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

    pub async fn delete_profile(&self, user_id: &Uuid, profile_id: Uuid) -> Result<(), StateError> {
        self.db
            .delete_profile(user_id, profile_id)
            .await
            .map_err(StateError::from)
    }

    pub async fn delete_profiles(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db
            .delete_all_profiles_for(user_id)
            .await
            .map_err(StateError::from)
    }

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

    pub async fn update_credentials(
        &self,
        user_id: &Uuid,
        credentials: RegistrationCredentials,
    ) -> Result<(), StateError> {
        let password = Crypto::hash_password(credentials.master_password_hash.as_bytes())?;
        let old_email = self.db
            .update_credentials(
                user_id,
                &credentials.email,
                password,
                &credentials.protected_symmetric_key,
            )
            .await?;
        // updated was email
        if old_email != credentials.email {
            let user = self.db.get_user(user_id).await?;
            let user_name = self.get_user_name(&user).await?;
            SMTP::email_change(&old_email, &user_name, &credentials.email).await?;
        }
        Ok(())
    }

    pub async fn revoke_consent(&self, user_id: &Uuid, consent_id: Uuid) -> Result<(), StateError> {
        self.db
            .revoke_consent(user_id, consent_id)
            .await
            .map_err(StateError::from)
    }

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

    pub async fn get_consents_for(&self, user_id: &Uuid) -> Result<Vec<ConsentItem>, StateError> {
        self.db
            .get_consents_for(user_id)
            .await
            .map_err(StateError::from)
    }

    pub async fn get_claim_ids(&self) -> Result<ProfileScopeIds, StateError> {
        self.db.get_scope_ids().await.map_err(StateError::from)
    }

    pub async fn delete_consents(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db
            .delete_consents_for(user_id)
            .await
            .map_err(StateError::from)
    }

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

    pub async fn save_access(&self, consent_id: &Uuid) -> Result<(), StateError> {
        self.db
            .save_access(&consent_id)
            .await.map_err(|err| {
            println!("{err:?}");
            StateError::DatabaseError(err)
        })
    }

    pub async fn delete_token(&self, client_id: &Uuid, token: &String) -> Result<(), StateError> {
        self.db
            .delete_token(client_id, &token)
            .await
            .map_err(StateError::from)
    }

    pub async fn introspect_token(
        &self,
        client_id: &Uuid,
        token: &String,
        token_type: &Option<TokenType>,
        iss: String,
    ) -> Result<IntrospectResponse, StateError> {
        match self.db.introspect_token(client_id, token, token_type).await? {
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

    pub async fn validate_token(
        &self,
        client: &Client,
        token: &String,
    ) -> Result<Uuid, TokenError> {
        let refresh_token_op = self
            .db
            .check_refresh_token_exists(client, token)
            .await
            .map_err(|_| TokenError::ServerError)?;
        match refresh_token_op {
            Some(consent_id) => Ok(consent_id),
            None => Err(TokenError::InvalidGrant),
        }
    }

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

    pub async fn get_consent_key(&self, consent_id: &Uuid) -> Result<String, StateError> {
        self.db
            .get_consent_key(consent_id)
            .await
            .map_err(StateError::from)
    }

    pub async fn renew_tokens(
        &self,
        consent_id: Uuid,
        requested_scopes: &HashSet<ScopeType>,
        key: String,
    ) -> Result<TokenResponse, StateError> {
        self.db.delete_oauth_tokens(&consent_id).await?;
        let access_token = Crypto::generate_token(32);
        let refresh_token = Crypto::generate_token(20);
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

    pub async fn get_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<FlatSharedProfile, StateError> {
        self.db.get_shared_claims(user_id, consent_id).await.map_err(StateError::from)
    }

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

    pub async fn update_session(
        &self,
        user_id: &Uuid,
        setting: SessionSettings,
    ) -> Result<(), StateError> {
        self.db
            .update_session(user_id, setting.duration)
            .await
            .map_err(StateError::from)
    }

    pub async fn get_session(&self, user_id: &Uuid) -> Result<SessionSettings, StateError> {
        let duration = self.db.get_session(user_id).await?;
        Ok(SessionSettings { duration })
    }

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

    pub async fn get_login_history(&self, user_id: &Uuid) -> Result<LoginHistory, StateError> {
        self.db
            .get_login_history(user_id)
            .await
            .map_err(StateError::from)
    }

    pub async fn use_exists(&self, user_id: &Uuid) -> Result<(), StateError> {
        let _ = self.db.get_user(user_id).await?;
        Ok(())
    }
    
    pub async fn client_exists(&self, client_id: &Uuid) -> Result<(), StateError> {
        let _ = self.db.get_client(client_id).await?;
        Ok(())
    }

    pub async fn check_client_email(&self, client_email: ClientEmail) -> Result<(), StateError> {
        self.db.check_client_email(&client_email.email).await?;
        let code = Crypto::generate_login_code();
        println!("{code:?}");
        SMTP::business_login(&client_email.email, &code).await?;
        let hash = Crypto::hash_password(code.as_bytes())?;
        self.db.save_login_code(&client_email.email, &hash).await?;
        Ok(())
    }

    pub async fn login_client(&self, client: ClientLogin) -> Result<Uuid, StateError> {
        let saved_code = self.db.get_login_code(&client.email).await?;
        Crypto::verify_password(&saved_code, client.code.as_bytes())?;
        let client_id = self.db.get_client_id(&client.email).await?;
        Ok(client_id)

    }

    pub async fn about_client(&self, client_id: &Uuid) -> Result<AboutClient, StateError> {
         let client = self.db.get_client(client_id).await.map_err(StateError::from)?;
        Ok(AboutClient {
            logo: client.logo.clone(),
            name: client.name.clone(),
            id: client_id.clone(),
        })
    }

    pub async fn get_client_auth_info(&self, client_id: &Uuid) -> Result<ClientCredentials, StateError> {
        let credentials = self.db.get_client_credentials(client_id).await?;
        Ok(ClientCredentials::from(credentials))
    }

    pub async fn get_client_email(&self, client_id: &Uuid) -> Result<String, StateError> {
        let credentials = self.db.get_client_credentials(client_id).await?;
        Ok(credentials.contact_email.clone())
    }

    pub async fn registered_scopes(&self, client_id: &Uuid) -> Result<Vec<RegisteredScope>, StateError> {
        self.db.get_registered_scopes(client_id).await.map_err(StateError::from)
    }

    pub async fn registered_urls(&self, client_id: &Uuid) -> Result<Vec<String>, StateError> {
        self.db.registered_urls(client_id).await.map_err(StateError::from)
    }

    pub async fn delete_client(&self, client_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_client(client_id).await.map_err(StateError::from)
    }

    pub async fn register_scopes(&self, client_id: &Uuid, scopes: Vec<RequestedScope>) -> Result<VerificationStatus, StateError> {
        let registered = self.db.get_registered_scopes(client_id).await?;
        let new = find_new_scope(&scopes, &registered);
        let delete = find_new_scope(&registered, &scopes);
        let modified = find_modified_scope(&scopes, &registered);
        let current_status = self.db.get_client_credentials(client_id).await?;
        if new.is_empty() && delete.is_empty() && modified.is_empty() {
            return Ok(VerificationStatus::from(&current_status.verification_status.name));
        }
        self.db.delete_client_scopes(client_id,
                                     delete.iter()
                                         .map(|s| s.scope_type_id.clone())
                                         .collect()).await?;

        if !new.is_empty() || !modified.is_empty() {
            self.db.update_client_scopes(client_id, new, modified).await?;
            return Ok(VerificationStatus::InReview)
        }
        Ok(VerificationStatus::from(&current_status.verification_status.name))
    }

    pub async fn update_client_auth(&self, client_id: &Uuid, settings: AuthSettings) -> Result<(), StateError> {
        self.update_redirects(client_id, settings.redirects).await?;
        self.db.update_client_auth(client_id, settings.key, settings.auth_method).await?;
        Ok(())
    }

    pub async fn update_redirects(&self, client_id: &Uuid, redirects: Vec<Url>) -> Result<(), StateError> {
        let saved_redirects = self.db.get_client_redirects(client_id).await?;
        let redirects: Vec<_> = redirects.into_iter().map(|v| v.to_string()).collect();
        let new_redirects = find_new(&redirects, &saved_redirects);
        let delete_redirects = find_new(&saved_redirects, &redirects);
        println!("{new_redirects:?}, {delete_redirects:?}");
        self.db.update_redirects(client_id, new_redirects, delete_redirects).await.map_err(StateError::from)
    }

    pub async fn update_contact_email(&self, client_id: &Uuid, email: UpdateEmail) -> Result<(), StateError> {
        let old_email = self.db.update_contact_email(client_id, &email.email).await?;
        let client = self.db.get_client(client_id).await?;
        SMTP::email_change(&old_email, &client.name, &email.email).await?;
        Ok(())
    }

    pub async fn preregister_client(&self, client: NewClient) -> Result<(), StateError> {
        match self.db.get_client_id(&client.contact_email).await {
            Ok(_) => Err(StateError::AlreadyExists),
            Err(DatabaseError::NotFound(_)) => {
                let code = Crypto::generate_token(20);
                let hash = Crypto::hash_password(&code.as_bytes())?;
                self.db.save_login_code(&client.contact_email, &hash).await?;
                let registration = serde_json::to_string(&client)?;
                SMTP::business_welcome(&client.contact_email, &client.name, &code).await?;
                self.db.save_temporary_registration(&client.contact_email, registration).await?;
                Ok(())
            },
            Err(e) => Err(StateError::from(e)),
        }
    }

    pub async fn register_client(&self, client: ClientLogin) -> Result<Uuid, StateError> {
        let saved_code = self.db.get_login_code(&client.email).await?;
        Crypto::verify_password(&saved_code, client.code.as_bytes())?;
        let id = self.db.register_client(&client.email).await?;
        Ok(id)
    }

    pub async fn save_files(&self, client_id: &Uuid, file: UploadForm) -> Result<(), StateError> {
        let directory = self.get_directory(client_id)?.join(file.name.0);
        fs::create_dir_all(directory.clone())?;
        let full_path = directory.join(file.file.file_name.unwrap_or("tmp".to_string()));
        file.file.file.persist(full_path).map_err(|err| StateError::IOError(err.error))?;
        Ok(())
    }

    pub fn get_directory(&self, client_id: &Uuid) -> Result<PathBuf, StateError> {
        let current_dir = current_dir()?;
        Ok(current_dir.join("uploads").join(format!("{client_id}")))
    }
    
    async fn get_gdpr_profiles(&self, user_id: &Uuid) -> Result<Vec<GdprProfile>, StateError> {
        let profiles = self.db.get_profiles_for(user_id).await?;
        let mut gdpr_profiles = vec![];
        for profile in profiles.into_iter() {
            let final_profile = GdprProfile::try_from(profile)?;
            gdpr_profiles.push(final_profile);
        }
        Ok(gdpr_profiles)
    }
    pub async fn get_requested_data(&self, user_id: &Uuid, data_type: DataType) -> Result<RequestedData, StateError> {
        let data = match data_type {
            DataType::All => {
                let profiles = self.get_gdpr_profiles(user_id).await?;
                let consents = self.db.get_full_consents_for(user_id).await?;
                let gdpr_consents = consents.into_iter().map(|c| c.into()).collect();
                RequestedData::All(AllData { profiles, consents: gdpr_consents })
            }
            DataType::Profiles => {
                let profiles = self.get_gdpr_profiles(user_id).await?;
                RequestedData::Profiles(profiles)
            }
            DataType::Consents => {
                let consents = self.db.get_full_consents_for(user_id).await?;
                let gdpr_consents = consents.into_iter().map(|c| c.into()).collect();
                RequestedData::Consents(gdpr_consents)
            }
        };
        Ok(data)
    }
}
