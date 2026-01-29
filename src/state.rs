use std::collections::HashSet;
use std::env;
use sea_orm::DatabaseConnection;
use crate::data_models::{AcceptedScope, AccessHistory, AccessHistoryBrief, ActiveIntrospectResponse, AuthRequest, Client, Consent, ConsentFull, ConsentItem, ExpireAfter, IdToken, IntrospectResponse, Profile, ProfileCategory, ProfileScopeIds, RegisteredScope, SharedProfileUpdate, TokenResponse, TokenType, UploadProfile, User, UserInfoResponse};
use crate::errors::{RequestError, SSOError, StateError};
use uuid::Uuid;
use jwk_kit::jwk::Jwks;
use time::OffsetDateTime;
use crate::crypto::Crypto;
use crate::data_models::requsts::TokenInfoRequest;
use crate::data_models::scope::ScopeType;
use crate::database::Database;
use crate::jwt::Jwt;
use crate::routes::{LoginCredentials, RegistrationCredentials};

#[derive(Debug, Clone)]
pub struct AppState {
    db: Database,
    crypto: Crypto,
    jwt: Jwt,
}

impl AppState {
    pub fn new(conn: DatabaseConnection, redis_client: redis::Client, jwt_path: String) -> Self {
        Self {
            db: Database::new(conn, redis_client),
            crypto: Crypto::new(),
            jwt: Jwt::new(jwt_path)
        }
    }

    pub async fn generate_and_save_jwks(&self) -> Result<(), StateError> {
        let jwks = self.jwt.generate_keys()?;
        self.db.save_jwks(jwks).await.map_err(StateError::from)
    }

    pub async fn validate_client(&self, client: &Client) -> Result<(), StateError> {
        self.db.validate_client(client).await.map_err(|err| StateError::DatabaseError(err))?;
        self.db.validate_redirect_url(client).await.map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidClient)))
    }
    
    pub async fn save_auth_request(&self, auth_request: &AuthRequest,) -> Result<(), StateError> {
        let value = serde_json::to_string(&auth_request.pkce()).map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidRequest)))?;
        self.db.save_auth_request(&auth_request.client, value, auth_request.nonce.clone(),
                                  auth_request.oidc_scope(), auth_request.is_openid()).await.map_err(StateError::from)
    }
    
    pub async fn check_user(&self, user_id: &Uuid) -> Result<bool, StateError> {
        self.db.user_exists(user_id).await.map_err(StateError::from)
    }
    
    pub async fn validate_redirect_uri_from_auth(&self, client: &Client) -> Result<(), StateError> {
        self.db.validate_redirect_url_auth(&client).await.map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidClient)))
    }

    pub async fn get_jwks(&self) -> Result<Jwks, StateError> {
        self.db.get_jwks().await.map_err(StateError::from)
    }

    pub async fn get_auth_code(&self, consent_id: Uuid) -> Result<String, StateError> {
        let auth_code = self.crypto.generate_auth_code().ok_or(StateError::TokenGenerationError)?;
        self.db.save_auth_code(&auth_code, consent_id).await.map_err(|err| StateError::DatabaseError(err))?;
        Ok(auth_code)
    }

    pub async fn delete_after_token(&self, client: &Client, auth_code: String) -> Result<(), StateError> {
        self.db.delete_after_token(client, auth_code).await.map_err(StateError::from)
    }

    pub async fn get_client_key(&self, client: &Client) -> Result<String, StateError> {
        self.db.get_client_key(client).await.map_err(StateError::from)
    }

    pub async fn create_consent(&self, user_id: &Uuid, consent: &Consent) -> Result<Uuid, StateError> {
        self.db.create_consent(user_id, consent).await.map_err(StateError::from)
    }

    pub async fn login_user(&self, credentials: &LoginCredentials) -> Result<(Uuid, String), StateError> {
        let logged_user = self.db.login_user(&credentials.email).await
            .map_err(|err| StateError::DatabaseError(err))?;
        Crypto::verify_password(&logged_user.password, credentials.master_password_hash.as_bytes())?;
        let now = OffsetDateTime::now_utc();
        self.db.set_last_auth(&logged_user.id, now).await?;
        Ok((logged_user.id.clone(), logged_user.key.clone()))
    }

    pub async fn register(&self, registration: RegistrationCredentials) -> Result<Uuid, StateError> {
        if self.db.check_email_exists(&registration.email).await? {
            return Err(StateError::Request(RequestError::UserAlreadyRegistered));
        }
        let password = Crypto::hash_password(registration.master_password_hash.as_bytes())?;
        self.db.register_user(&registration.email, password, registration.protected_symmetric_key).await
            .map_err(StateError::from)
    }

    pub async fn create_oidc_token(&self, client: &Client, scopes: &Vec<AcceptedScope>,
                             consent_id: Uuid ) -> Result<String, StateError> {
        let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
        let user = self.db.get_profile(&profile_id).await?;
        let user_id = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let scope_types: HashSet<_> = scopes.iter().map(|sc| sc.scope_type).collect();
        let mut id_token = IdToken::new_with_scope(scopes)?;
        let last_auth = self.db.get_last_auth(&user.user_id).await?;
        id_token.sub = user_id;
        id_token.aud = client.id.to_string();
        id_token.nonce = self.db.get_nonce(&client).await?;
        id_token.auth_time = last_auth.assume_utc().unix_timestamp();
        let kids = self.db.get_jwks_kids().await?;
        let encoded_token = self.jwt.encode(&id_token, kids)?;
        self.db.save_id_token(&consent_id, &encoded_token, &id_token, &scope_types).await?;
        Ok(encoded_token)

    }

    pub async fn validate_pkce(&self, client: &Client, code_verifier: &String) -> Result<(), StateError> {
        let pkce = self.db.get_pkce(client).await?;
        pkce.verify(code_verifier).map_err(|err| StateError::Request(RequestError::Sso(err)))
    }
    
    pub async fn create_id_token_if_requested(&self, client: &Client, consent_id: Uuid, scopes: &Vec<AcceptedScope>) -> Result<Option<String>, StateError> {
        if self.db.has_open_id(&client).await? {
            return Ok(self.create_oidc_token(&client, scopes, consent_id).await.ok());
        }
        Ok(None)
    }
    pub async fn get_tokens(&self, client: &Client, auth_code: &String, requested_scopes: &HashSet<ScopeType>) -> Result<TokenResponse, StateError> {
        let consent_id  = self.db.validate_auth_code(auth_code).await?;
        let access_token = self.crypto.generate_token().ok_or(StateError::TokenGenerationError)?;
        let refresh_token = self.crypto.generate_token().ok_or(StateError::TokenGenerationError)?;
        let granted_scope = self.match_scopes(&consent_id, requested_scopes).await?;
        let requested_oidc_scope = self.db.get_oidc_requested_scopes(client).await?;
        let granted_oidc_scope = self.match_scopes(&consent_id, &requested_oidc_scope).await?;
        let granted_scope_type = granted_scope.iter().map(|asc| asc.scope_type).collect::<HashSet<ScopeType>>();
        self.db.save_oauth_tokens(&consent_id, access_token.clone(), refresh_token.clone(), &granted_scope_type).await?;
        let oidc_token = self.create_id_token_if_requested(client, consent_id, &granted_oidc_scope).await?;
        Ok(TokenResponse::new(access_token, refresh_token, granted_scope, granted_oidc_scope, oidc_token))
    }
    
    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, StateError> {
        self.db.get_user(user_id).await.map_err(StateError::from)
    }
    
    pub async fn update_user(&self, user: User) -> Result<User, StateError> {
        self.db.update_user(user).await.map_err(StateError::from)
    }
    
    pub async fn delete_user(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_user(user_id).await.map_err(StateError::from)
    }

    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, StateError> {
        self.db.get_profiles_for(user_id).await.map_err(StateError::from)
    }

    pub async fn get_profile(&self, profile_id: Uuid) -> Result<Profile, StateError> {
        self.db.get_profile(&profile_id).await.map_err(StateError::from)
    }

    pub async fn update_profile(&self, profile_id: Uuid, profile: UploadProfile) -> Result<(), StateError> {
        self.db.update_profile(profile_id, profile).await.map_err(StateError::from)
    }

    pub async fn get_consent_info(&self, profile_id: Uuid) -> Result<Vec<SharedProfileUpdate>, StateError> {
        self.db.get_consent_info(profile_id).await.map_err(StateError::from)
    }
    pub async fn delete_profile(&self, user_id: Uuid) -> Result<(), StateError> {
        self.db.delete_profile(user_id).await.map_err(StateError::from)
    }

    pub async fn delete_profiles(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_all_profiles_for(user_id).await.map_err(StateError::from)
    }
    
    pub async fn create_profile(&self, user_id: &Uuid, profile: UploadProfile) -> Result<(), StateError> {
        self.db.create_profile(user_id, profile).await.map_err(StateError::from)
    }

    pub async fn get_access_history_for_user(&self, user_id: Uuid) -> Result<Vec<AccessHistoryBrief>, StateError> {
        self.db.get_access_history_for_user(user_id).await.map_err(StateError::from)
    }

    pub async fn get_access_history_for_consent(&self, consent_id: Uuid) -> Result<AccessHistory, StateError> {
        self.db.get_access_history_for_consent(consent_id).await.map_err(StateError::from)
    }

    pub async fn get_consent(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<ConsentFull, StateError> {
        self.db.get_consent(user_id, consent_id).await.map_err(StateError::from)
    }

    pub async fn revoke_consent(&self, user_id: &Uuid, consent_id: Uuid) -> Result<(), StateError> {
        self.db.revoke_consent(user_id, consent_id).await.map_err(StateError::from)
    }

    pub async fn change_expiration(&self, user_id: Uuid, consent_id: Uuid, expire_after: ExpireAfter) -> Result<(), StateError> {
        self.db.update_expiration(user_id, consent_id, expire_after.days).await.map_err(StateError::from)
    }

    pub async fn update_shared_claims(&self, user_id: &Uuid, consent_id: Uuid, scopes: Vec<AcceptedScope>) -> Result<(), StateError> {
        self.db.update_granted_scopes(user_id, consent_id, scopes).await.map_err(StateError::from)
    }

    pub async fn get_consents_for(&self, user_id: &Uuid) -> Result<Vec<ConsentItem>, StateError> {
        self.db.get_consents_for(user_id).await.map_err(StateError::from)
    }

    pub async fn get_claim_ids(&self) -> Result<ProfileScopeIds, StateError> {
        self.db.get_scope_ids().await.map_err(StateError::from)
    }

    pub async fn delete_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid, scope_ids: &Vec<i32>) -> Result<(), StateError> {
        self.db.delete_shared_claims(user_id, consent_id, scope_ids).await.map_err(StateError::from)
    }

    pub async fn delete_consents(&self, user_id: &Uuid) -> Result<(), StateError> {
        self.db.delete_consents_for(user_id).await.map_err(StateError::from)
    }

    pub async fn add_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid, scopes: Vec<AcceptedScope>) -> Result<(), StateError> {
        self.db.add_shared_claims(user_id, consent_id, scopes).await.map_err(StateError::from)
    }

    pub async fn get_user_info(&self, access_token: String) -> Result<UserInfoResponse, StateError> {
        let consent_id = self.db.check_access_token_exists(&access_token).await?
            .ok_or(RequestError::Sso(SSOError::InvalidGrant))?;
        let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
        let user_id = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let assigned_scope = self.db.get_assigned_scopes(&access_token).await?;
        let scopes = self.match_scopes(&consent_id, &assigned_scope.into_iter().collect()).await?;
        Ok(UserInfoResponse::new(user_id, &scopes))
    }

    pub async fn delete_token(&self, token: TokenInfoRequest) -> Result<(), StateError> {
        if token.token_type.is_some() && token.token_type.unwrap() == TokenType::ID {
            return Err(StateError::NotSupported("ID token type".to_string()))
        }
        self.db.delete_token(&token.client, &token.token).await.map_err(StateError::from)
    }

    pub async fn introspect_token(&self, token: TokenInfoRequest) -> Result<IntrospectResponse, StateError> {
        match self.db.introspect_token(&token.client, &token.token, &token.token_type).await? {
            None => Ok(IntrospectResponse::inactive()),
            Some(token_info) => {
                let sub = Crypto::hash_user_id(token_info.consent.shared_profile.id.as_bytes(),
                &token_info.consent.id.to_string())?;
                let iss = env::var("ISS_NAME").expect("Failed to find ISS_NAME in .env");
                let assigned_scopes = self.db.get_assigned_scopes(&token.token).await?;
                let assigned_scope_s: Vec<_> = assigned_scopes.into_iter().map(|s| s.to_string()).collect();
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

    pub async fn validate_token(&self, client: &Client, token: &String) -> Result<Uuid, StateError> {
        match self.db.check_refresh_token_exists(client, token).await? {
            Some(consent_id) => Ok(consent_id),
            None => Err(StateError::Request(RequestError::Sso(SSOError::InvalidGrant)))
        }
    }

    pub async fn match_scopes(&self, consent_id: &Uuid, requested_scopes: &HashSet<ScopeType>) -> Result<Vec<AcceptedScope>, StateError> {
        let accepted_scopes = self.db.get_granted_scopes(&consent_id).await?;
        let requested_scope_empty = requested_scopes.is_empty();
        let mut allowed_scopes = vec![];
        for scope in accepted_scopes.into_iter() {
            // if requested scope is empty, them check only registered
            if requested_scope_empty || requested_scopes.contains(&scope.scope_type)  {
                allowed_scopes.push(scope);
            }
        }
        Ok(allowed_scopes)
    }

    pub async fn match_requested_with_registered(&self, client: &Client, full_requested_scopes: HashSet<ScopeType>) -> Result<Vec<RegisteredScope>, StateError> {
        let registered = self.db.get_registered_scopes(client).await?;
        let mut scopes = vec![];
        for saved_scope in registered.into_iter() {
            if full_requested_scopes.contains(&saved_scope.scope_type) {
                scopes.push(saved_scope);
            }
        }
        Ok(scopes)
    }

    pub async fn renew_tokens(&self, consent_id: Uuid, requested_scopes: &HashSet<ScopeType>) -> Result<TokenResponse, StateError> {
        self.db.delete_oauth_tokens(&consent_id).await?;
        let access_token = self.crypto.generate_token().ok_or(StateError::TokenGenerationError)?;
        let refresh_token = self.crypto.generate_token().ok_or(StateError::TokenGenerationError)?;
        let scopes = self.match_scopes(&consent_id, requested_scopes).await?;
        let scope_types = scopes.iter().map(|asc| asc.scope_type).collect::<HashSet<ScopeType>>();
        self.db.save_oauth_tokens(&consent_id, access_token.clone(), refresh_token.clone(), &scope_types).await?;
        Ok(TokenResponse::new(access_token, refresh_token, scopes, vec![], None))
    }

    pub async fn get_categories_for(&self, user_id: &Uuid,) -> Result<Vec<String>, StateError> {

        let mut result: Vec<_> = ProfileCategory::predefined().into_iter().map(|pr| pr.to_string()).collect();
        let user_specific =  self.db.get_profile_categories_for(user_id).await?;
        for user_cat in user_specific.into_iter() {
            if let ProfileCategory::Other(_) = &user_cat {
                result.push(user_cat.to_string());
            }
        }
        Ok(result)
    }
}
