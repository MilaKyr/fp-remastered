use std::collections::{HashMap, HashSet};
use async_trait::async_trait;
use jwk_kit::jwk::Jwks;
use time::{Date, OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Client, Consent, ConsentFull, ConsentItem, FlatSharedProfile, KeyType, LoginHistory, Profile, ProfileCategory, ProfileScopeIds, RegisteredScope, RelyingPartyUserBrief, RequestedScope, ScopeType, TokenType, UpdatedClaims, UploadProfile, User, PKCE};
use crate::data_models::business::{OIDCAuthMethod};
use crate::data_models::relying_party::RelyingPartyEncrypted;
use crate::data_models::user::{LoggedUserModel, PartialUserUpload};
use crate::database::postgres::partial_models::{ClientCredentials, ClientKeys, TokenInfoModel};
use crate::errors::DatabaseError;


#[async_trait]
pub trait DatabaseLike: DatabaseLikeClone {
    async fn get_user(&self, user_id: &Uuid) -> Result<User, DatabaseError>;

    /// Verifies user
    async fn verify_user(&self, user_id: &Uuid) -> Result<bool, DatabaseError>;

    /// Set's user's last authentication datetime
    async fn set_last_auth(
        &self,
        auth_id: &Uuid,
        time: OffsetDateTime,
    ) -> Result<(), DatabaseError>;

    /// Gets user's last authentication datetime
    async fn get_last_auth(
        &self,
        consent_id: &Uuid,
    ) -> Result<PrimitiveDateTime, DatabaseError>;

    /// Deletes user
    async fn delete_user(&self, user_id: &Uuid) -> Result<(), DatabaseError>;

    /// Saves OTP secret
    async fn save_otp_secret(
        &self,
        user_id: &Uuid,
        secret: &String,
    ) -> Result<(), DatabaseError>;

    /// Gets OTP secret
    async fn get_otp_secret(&self, user_id: &Uuid) -> Result<String, DatabaseError>;

    /// Disables OTP
    async fn disable_otp(&self, user_id: &Uuid) -> Result<(), DatabaseError>;

    /// Enables OTP
    async fn enable_otp(&self, user_id: &Uuid) -> Result<(), DatabaseError>;

    /// Checks if OTP is enabled
    async fn enabled_otp(&self, user_id: &Uuid) -> Result<bool, DatabaseError>;

    /// Saves security (recovery) codes for 2FA
    async fn save_security_codes(
        &self,
        user_id: &Uuid,
        security_codes: &Vec<String>,
    ) -> Result<(), DatabaseError>;

    /// Checks the security (recovery) code in the database
    async fn use_security_code(
        &self,
        user_id: &Uuid,
        security_code: &String,
    ) -> Result<(), DatabaseError>;

    /// Partially updates the user
    async fn update_user_partially(
        &self,
        user_id: &Uuid,
        partial_user_upload: PartialUserUpload,
    ) -> Result<(), DatabaseError>;

    /// Enables/disables login history
    async fn set_login(&self, user_id: &Uuid, on: bool) -> Result<(), DatabaseError>;

    /// Gets login history
    async fn get_login_history(&self, user_id: &Uuid) -> Result<LoginHistory, DatabaseError>;

    /// Records login history if enabled
    async fn try_record_login_history(
        &self,
        user_id: &Uuid,
        time: OffsetDateTime,
        user_agent: String,
    ) -> Result<(), DatabaseError>;

    /// Get JWKS
    async fn get_jwks(&self) -> Result<Jwks, DatabaseError>;

    /// Get JWKS with KIDs
    async fn get_jwks_kids(&self) -> Result<HashMap<KeyType, String>, DatabaseError>;

    /// Saves JWKS
    async fn save_jwks(&self, jwks: Jwks) -> Result<(), DatabaseError>;

    /// Validates redirect URI from authentication endpoint
    async fn validate_redirect_url_auth(
        &self,
        client: &Client,
    ) -> Result<(), DatabaseError>;

    /// Saves authorisation code
    async fn save_auth_code(
        &self,
        auth_code: &String,
        consent_id: Uuid,
    ) -> Result<(), DatabaseError>;

    /// Gets consent if exists
    async fn get_consent_if_exists(&self, user_id: &Uuid, client_id: &Uuid) -> Option<Uuid>;

    /// Gets tokens associated with consent
    async fn get_tokens(&self, consent_id: &Uuid) -> Result<Option<(String, String)>, DatabaseError>;

    /// Get consents for user
    async fn get_full_consents_for(&self, user_id: &Uuid) -> Result<Vec<ConsentFull>, DatabaseError>;

    /// Validates authorisation code
    async fn validate_auth_code(
        &self,
        client_id: &Uuid,
        code: &String,
    ) -> Result<Uuid, DatabaseError>;

    /// Gets nonce value
    async fn get_nonce(&self, client: &Client) -> Result<Option<String>, DatabaseError>;

    /// Gets PKCE
    async fn get_pkce(&self, client: &Client) -> Result<PKCE, DatabaseError>;

    /// Gets indicator if openid scope was requested
    async fn has_open_id(&self, client: &Client) -> Result<bool, DatabaseError>;

    /// Gets scope associated with OpenID
    async fn get_oidc_requested_scopes(
        &self,
        client: &Client,
    ) -> Result<HashSet<ScopeType>, DatabaseError>;

    /// Gets encrypted symmetric key associated with consent
    async fn get_consent_key(&self, consent_id: &Uuid) -> Result<String, DatabaseError>;

    /// Saves authorisation request
    async fn save_auth_request(
        &self,
        client_id: &Uuid,
        client_redirect_uri: &String,
        pkce: String,
        nonce: Option<String>,
        oidc_scope: HashSet<ScopeType>,
        is_open_id: bool,
    ) -> Result<(), DatabaseError>;

    /// Deletes after authorisation code was exchanged for token
    async fn delete_after_token(
        &self,
        consent_id: &Uuid,
        client: &Client,
        auth_code: String,
    ) -> Result<(), DatabaseError>;

    /// Gets client keys
    async fn get_client_keys(&self, client_id: &Uuid) -> Result<ClientKeys, DatabaseError>;

    /// Authorizes RP
    async fn authorise_client(
        &self,
        client_id: &Uuid,
        redirect_uri: &String,
    ) -> Result<bool, DatabaseError>;

    /// Gets the RP
    async fn get_client(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyEncrypted, DatabaseError>;

    /// Get basic information about client
    async fn get_client_basic(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyUserBrief, DatabaseError>;

    /// Validates redirection URI registered by RP
    async fn validate_redirect_url(&self, client: &Client) -> Result<(), DatabaseError>;

    /// Gets registerted by RP scope
    async fn get_registered_scopes(
        &self,
        client_id: &Uuid,
    ) -> Result<Vec<RegisteredScope>, DatabaseError>;

    /// Gets assigned scope to the token
    async fn get_assigned_scopes(
        &self,
        token: &String,
    ) -> Result<Vec<ScopeType>, DatabaseError>;

    /// Gets scopes granted by the user
    async fn get_granted_scopes(
        &self,
        consent_id: &Uuid,
    ) -> Result<Vec<AcceptedScope>, DatabaseError>;

    /// Update shared claims
    async fn update_shared_claims(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
        scopes: UpdatedClaims,
    ) -> Result<(), DatabaseError>;

    /// Save OAuth tokens
    async fn save_oauth_tokens(
        &self,
        consent_id: &Uuid,
        access_token: String,
        refresh_token: String,
        granted_scope: &HashSet<ScopeType>,
    ) -> Result<(), DatabaseError>;

    /// Delete token
    async fn delete_token(
        &self,
        client_id: &Uuid,
        token: &String,
    ) -> Result<(), DatabaseError>;

    /// Delete OAuth tokens
    /// Before deleting, saves them in case they will be requested again
    async fn delete_oauth_tokens(&self, consent_id: &Uuid) -> Result<(), DatabaseError>;

    /// Introspect token
    async fn introspect_token(
        &self,
        client_id: &Uuid,
        token: &String,
        token_type: &Option<TokenType>,
    ) -> Result<Option<TokenInfoModel>, DatabaseError>;

    /// Checks if refresh token exists
    async fn check_refresh_token_exists(
        &self,
        client_id: &Uuid,
        token: &String,
    ) -> Result<Option<Uuid>, DatabaseError>;

    /// Check if access token exists
    async fn check_access_token_exists(
        &self,
        token: &String,
    ) -> Result<Option<Uuid>, DatabaseError>;

    /// Create new consent
    async fn create_consent(
        &self,
        user_id: &Uuid,
        consent: &Consent,
    ) -> Result<Uuid, DatabaseError>;

    /// Gets consent
    async fn get_consent(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
    ) -> Result<ConsentFull, DatabaseError>;

    /// Saves access to user's data
    async fn save_access(&self, consent_id: &Uuid) -> Result<(), DatabaseError>;

    /// Revoke consent
    async fn revoke_consent(
        &self,
        user_id: &Uuid,
        consent_id: Uuid,
    ) -> Result<(), DatabaseError>;

    /// Deletes all user's consents
    async fn delete_consents_for(&self, user_id: &Uuid) -> Result<(), DatabaseError>;

    //Update consent's expiration date
    async fn update_expiration(
        &self,
        user_id: Uuid,
        consent_id: Uuid,
        new_date: Date,
    ) -> Result<(), DatabaseError>;

    /// Get all consent for user
    async fn get_consents_for(
        &self,
        user_id: &Uuid,
    ) -> Result<Vec<ConsentItem>, DatabaseError>;

    /// Saves temporary registration until token is sent back
    async fn save_temporary_registration(&self, token: &String, registration: String) -> Result<(), DatabaseError>;

    /// Gets ptofile ID from consent ID
    async fn get_profile_id_from_consent(
        &self,
        consent_id: &Uuid,
    ) -> Result<Uuid, DatabaseError>;

    /// Logins user
    async fn login_user(&self, email: &String) -> Result<LoggedUserModel, DatabaseError>;

    /// Deletes all user's profiles
    async fn delete_all_profiles_for(&self, user_id: &Uuid) -> Result<(), DatabaseError>;

    /// Gets user's shared claims in specific consent
    async fn get_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<FlatSharedProfile, DatabaseError>;

    /// Checks if email is already registered
    async fn check_email_exists(&self, email: &String) -> Result<bool, DatabaseError>;

    /// Registers user
    async fn register_user(
        &self,
        id_token: &String,
    ) -> Result<(Uuid, String), DatabaseError>;

    /// Deletes pofile
    async fn delete_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
    ) -> Result<(), DatabaseError>;

    /// Gets all profiles for user
    async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, DatabaseError>;

    // Gets specific profile
    async fn get_profile(
        &self,
        user_id: &Uuid,
        profile_id: &Uuid,
    ) -> Result<Profile, DatabaseError>;

    /// Updates profile
    async fn update_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
        profile: UploadProfile,
    ) -> Result<(), DatabaseError>;

    /// Creates new profile
    async fn create_profile(
        &self,
        user_id: &Uuid,
        profile: UploadProfile,
    ) -> Result<Uuid, DatabaseError>;

    /// Gets all profile categories
    async fn get_profile_categories_for(
        &self,
        user_id: &Uuid,
    ) -> Result<Vec<ProfileCategory>, DatabaseError>;

    /// Update user's credentials
    async fn update_credentials(
        &self,
        user_id: &Uuid,
        email: &String,
        password: String,
        key: &String,
    ) -> Result<String, DatabaseError>;

    /// Gets scope IDs
    async fn get_scope_ids(&self) -> Result<ProfileScopeIds, DatabaseError>;

    /// Gets RP's name based on contact_email
    async fn check_client_email(&self, email: &String) -> Result<String, DatabaseError>;

    /// Gets RP's ID based on contact_email
    async fn get_client_id(&self, email: &String) -> Result<Uuid, DatabaseError>;

    /// Saves used login code
    async fn save_login_code(&self, email: &String, code: &String) -> Result<(), DatabaseError>;

    /// Gets login code
    async fn get_login_code(&self, email: &String) -> Result<String, DatabaseError>;

    /// Gets RP's credentials
    async fn get_client_credentials(&self, client_id: &Uuid) -> Result<ClientCredentials, DatabaseError>;

    /// Deletes RP
    async fn delete_client(&self, client_id: &Uuid) -> Result<(), DatabaseError>;

    /// Registered new URLs
    async fn registered_urls(&self, client_id: &Uuid) -> Result<Vec<String>, DatabaseError>;

    /// Deletes RP's scopes
    async fn delete_client_scopes(&self, client_id: &Uuid, scope_ids: Vec<i32>) -> Result<(), DatabaseError>;

    /// Updates RP scopes
    async fn update_client_scopes(&self, client_id: &Uuid, new: Vec<RequestedScope>, modified: Vec<RequestedScope>) -> Result<(), DatabaseError>;

    /// Gets RP's redirect URIs
    async fn get_client_redirects(&self, client_id: &Uuid) -> Result<Vec<String>, DatabaseError>;

    /// Updates RP redirect URIs
    async fn update_redirects(&self, client_id: &Uuid, new_redirects: Vec<String>,
                                  to_delete: Vec<String>) -> Result<(), DatabaseError>;

    /// Update client authentication methods and public key
    async fn update_client_auth(&self, client_id: &Uuid, key: String, auth_method: OIDCAuthMethod) -> Result<(), DatabaseError>;

    /// Gets RP's contact email
    async fn update_contact_email(&self, client_id: &Uuid, email: &String) -> Result<String, DatabaseError>;

    /// Registers RP
    async fn register_client(&self, code: &String) -> Result<Uuid, DatabaseError>;
}

pub trait DatabaseLikeClone {
    fn clone_box(&self) -> Box<dyn DatabaseLike + Send + Sync>;
}

impl<T> DatabaseLikeClone for T
where
    T: 'static + DatabaseLike + Clone + Send + Sync + ?Sized,
{
    fn clone_box(&self) -> Box<dyn DatabaseLike + Send + Sync> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn DatabaseLike + Send + Sync> {
    fn clone(&self) -> Box<dyn DatabaseLike + Send + Sync> {
        self.clone_box()
    }
}