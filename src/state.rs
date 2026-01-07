use std::collections::{BTreeMap, HashSet};
use std::env;
use sea_orm::DatabaseConnection;
use crate::data_models::{AcceptedScope, AccessHistory, AccessHistoryBrief, ActiveIntrospectResponse, Client, Consent, ConsentFull, ExpireAfter, IntrospectResponse, NewProfile, Profile, Scope, ScopeName, TokenResponse, TokenType, User, UserInfoResponse, PKCE};
use crate::errors::{RequestError, SSOError, StateError};
use uuid::Uuid;
use jwk_kit::jwk::Jwks;
use time::ext::NumericalDuration;
use jsonwebtoken::{encode, Header as Header2, Algorithm, EncodingKey};
use crate::crypto::Crypto;
use crate::data_models::requsts::TokenInfoRequest;
use crate::database::Database;
use crate::routes::RegistrationCredentials;

#[derive(Debug, Clone)]
pub struct AppState {
    db: Database,
    crypto: Crypto
}

impl AppState {
    pub fn new(conn: DatabaseConnection, redis_client: redis::Client) -> Self {
        Self {
            db: Database::new(conn, redis_client),
            crypto: Crypto::new()
        }
    }
    pub async fn validate_client(&self, client: &Client) -> Result<(), StateError> {
        self.db.validate_client(client).await.map_err(|err| StateError::DatabaseError(err))?;
        self.db.validate_redirect_url(client).await.map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidClient)))?;
        Ok(())
    }
    
    pub async fn save_auth_request(&self, 
                                   client: &Client, 
                                   pkce: PKCE, 
                                   nonce: Option<String>, 
                                   is_open_id: bool ) -> Result<(), StateError> {
        self.db.save_redirect_url_auth(&client).await?;
        self.save_pkce(&client, pkce).await?;
        if let Some(nonce_value) = nonce {
            self.db.save_nonce(client, &nonce_value).await.map_err(|err| StateError::DatabaseError(err))?;
        }
        if is_open_id {
            self.db.save_open_id(client).await.map_err(|err| StateError::DatabaseError(err))?;
        }
        Ok(())
    }
    
    pub async fn check_user(&self, user_id: &Uuid) -> Result<bool, StateError> {
        self.db.user_exists(user_id).await.map_err(|err| StateError::DatabaseError(err))
    }
    
    pub async fn validate_redirect_uri_from_auth(&self, client: &Client) -> Result<(), StateError> {
        self.db.validate_redirect_url_auth(&client).await.map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidClient)))
    }

    // pub async fn generate_and_save_jwks(&self) -> Result<(), Box<dyn StdError>> {
    //     // Generate an RSA key pair (private and public keys) with a 2048-bit modulus
    //     let (private_pem, public_pem) = generate_rsa_keypair_pem(2048)?;
    //     let current_dir = current_dir()?;
    //     write(current_dir.join(".examples/rsa/rsa-access-private.pem"), &private_pem)
    //         .map_err(|_| JwkError::PemWriteError)?;
    //     write(current_dir.join(".examples/rsa/rsa-access-public.pem"), &public_pem)
    //         .map_err(|_| JwkError::PemWriteError)?;
    //     // Extract the RSA modulus (n) and exponent (e) from the public key in PEM format
    //     let (n_b64, e_b64) = extract_rsa_n_e(&public_pem)?;
    //
    //     // Build a JWK (JSON Web Key) for the RSA key using the modulus and exponent
    //     let rsa_jwk = JwkBuilder::new("RSA")
    //         .set_key_use("sig")
    //         .set_algorithm("RS256")
    //         .set_key_id("rsa-key-1")
    //         .set_modulus(&n_b64)
    //         .set_exponent(&e_b64)
    //         .build()?;
    //
    //     // ----------------------------------
    //     // Generate an ECDSA key pair (private and public keys) for ES256 (P-256 curve)
    //     let (private_pem, public_pem) = generate_es256_keypair_pem()?;
    //     // Extract the EC curve coordinates (x, y) from the public key in PEM format
    //     let (x, y) = extract_es256_coordinates(&public_pem)?;
    //
    //     write(current_dir.join(".examples/ecdsa/ecdsa-access-private.pem"), &private_pem)
    //         .map_err(|_| JwkError::PemWriteError)?;
    //     write(current_dir.join(".examples/ecdsa/ecdsa-access-public.pem"), &public_pem)
    //         .map_err(|_| JwkError::PemWriteError)?;
    //     // Build a JWK for the ECDSA key using the curve type (P-256) and coordinates (x, y)
    //     let ec_jwk = JwkBuilder::new("EC")
    //         .set_key_use("sig")
    //         .set_algorithm("ES256")
    //         .set_key_id("ecdsa-key-1")
    //         .set_curve_type("P-256")
    //         .set_x_coordinate(&x)
    //         .set_y_coordinate(&y)
    //         .build()?;
    //
    //     // ----------------------------------
    //     // Create a JSON Web Key Set (JWKS) containing both the RSA and ECDSA keys
    //     let jwks = create_jwks(vec![rsa_jwk, ec_jwk]);
    //
    //     // Serialize the JWKS to a JSON string
    //     let jwks_json = serde_json::to_string_pretty(&jwks)
    //         .map_err(|_| JwkError::UnsupportedKeyType("serialization failed".into()))?;
    //
    //     // Print the JWKS (with RSA and ECDSA keys) in a readable format,
    //     // or write it to `jwks.json` using `std::fs::write`.
    //     let mut conn = self.client.get_multiplexed_async_connection().await
    //         .map_err(|err| StateError::DatabaseError(DatabaseError::RedisError(err)))?;
    //     redis::cmd("SET").arg(&["JWKS", &*jwks_json]).query_async::<()>(&mut conn).await
    //         .map_err(|err| StateError::DatabaseError(DatabaseError::RedisError(err)))?;
    //     Ok(())
    // }

    pub async fn get_jwks(&self) -> Result<Jwks, StateError> {
        self.db.get_jwks().await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_auth_code(&self, consent_id: Uuid) -> Result<String, StateError> {
        let auth_code = self.crypto.generate_auth_code().ok_or(StateError::TokenGenerationError)?;
        self.db.save_auth_code(&auth_code, consent_id).await.map_err(|err| StateError::DatabaseError(err))?;
        Ok(auth_code)
    }

    pub async fn save_pkce(&self,client: &Client, pkce: PKCE) -> Result<(), StateError> {
        let value = serde_json::to_string(&pkce).map_err(|_| StateError::Request(RequestError::Sso(SSOError::InvalidRequest)))?;
        self.db.save_pkce(client, value).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn delete_after_token(&self, client: &Client, auth_code: String) -> Result<(), StateError> {
        self.db.delete_after_token(client, auth_code).await.map_err(|err| StateError::DatabaseError(err))
    }


    pub async fn get_client_key(&self, client: &Client) -> Result<String, StateError> {
        self.db.get_client_key(client).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_scope(&self, client: &Client,  requested_scopes: HashSet<ScopeName>) -> Result<Vec<Scope>, StateError> {
        let saved = self.db.get_scope(client).await?;
        let mut scopes = vec![];
        for saved_scope in saved.into_iter() {
            if requested_scopes.contains(&saved_scope.name) {
                scopes.push(saved_scope);
            }
        }
        Ok(scopes)
    }
    
    pub async fn create_tokens(&self, consent_id: &Uuid) -> Result<(String, String), StateError> {
        let access_token = self.crypto.generate_token().ok_or(StateError::TokenGenerationError)?;
        let refresh_token = self.crypto.generate_token().ok_or(StateError::TokenGenerationError)?;
        self.db.save_tokens(consent_id, access_token.clone(), refresh_token.clone()).await.map_err(|err| StateError::DatabaseError(err))?;
        Ok((access_token, refresh_token))
    }


    pub async fn create_consent(&self, user_id: &Uuid, consent: &Consent) -> Result<Uuid, StateError> {
        self.db.create_consent(user_id, consent).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn login_user(&self, email: &String, master_password_hash: String) -> Result<(String, String), StateError> {
        let logged_user = self.db.login_user(email).await
            .map_err(|err| StateError::DatabaseError(err))?;
        Crypto::verify_password(&logged_user.password, master_password_hash.as_bytes())?;
        Ok((logged_user.id.to_string(), logged_user.key.clone()))
    }

    pub async fn register(&self, registration: RegistrationCredentials) -> Result<Uuid, StateError> {
        let password = Crypto::hash_password(registration.master_password_hash.as_bytes())?;
        self.db.register_user(&registration.email, &registration.name,
                              &registration.surname, password,
                              registration.protected_symmetric_key).await
            .map_err(|err| StateError::DatabaseError(err))
    }

    pub fn create_oidc_token(profile_id: &Uuid, client_id: &String, 
                             scopes: Vec<AcceptedScope>, consent_id: Uuid, 
                             nonce: Option<String>) -> Result<String, StateError> {
        let user_id = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let now_odt = time::OffsetDateTime::now_utc();
        let expire_at = now_odt.checked_add(60.minutes()).unwrap_or(now_odt);
        let mut claims = BTreeMap::new();
        let iss = env::var("ISS_NAME").expect("Failed to find ISS_NAME in .env");
        claims.insert("iss".to_string(), iss);
        claims.insert("aud".to_string(), client_id.to_string());
        claims.insert("sub".to_string(), user_id.to_string());
        claims.insert("exp".to_string(), expire_at.unix_timestamp().to_string());
        claims.insert("iat".to_string(), time::OffsetDateTime::now_utc().unix_timestamp().to_string());
        if let Some(nonce_value) = nonce {
            claims.insert("nonce".to_string(), nonce_value.to_string());
        }
        for scope in scopes.iter() {
             claims.insert(scope.name.to_string(), scope.value.clone());
        }
        let bytes = include_bytes!("../.examples/rsa/rsa-access-private.pem");
        let key = EncodingKey::from_rsa_pem(bytes).expect("Failed to load private key");
        match encode(&Header2::new(Algorithm::RS256), &claims, &key) {
             Ok(token_str) => {
                 Ok(token_str)
             },
             Err(err) => {
                 println!("jwt error {:?}", err);
                 Ok("empty".to_string())
             }
         }
    }

    pub async fn validate_pkce(&self, client: &Client, code_verifier: &String) -> Result<(), StateError> {
        let pkce = self.db.get_pkce(client).await?;
        pkce.verify(code_verifier).map_err(|err| StateError::Request(RequestError::Sso(err)))
    }
    
    pub async fn create_id_token_if_requested(&self, client: &Client, consent_id: Uuid, scopes: Vec<AcceptedScope>) -> Result<Option<String>, StateError> {
        let mut oidc_token = None;
        if self.db.has_open_id(&client).await? {
            let nonce = self.db.get_nonce(&client).await?;
            let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
            oidc_token = AppState::create_oidc_token(&profile_id, &client.id().to_string(), scopes, consent_id, nonce).ok();
        }
        Ok(oidc_token)
    }
    pub async fn get_tokens(&self, client: &Client, auth_code: &String) -> Result<TokenResponse, StateError> {
        let consent_id  = self.db.validate_auth_code(auth_code).await.map_err(|err| StateError::DatabaseError(err))?;
        let (access_token, refresh_token) = self.create_tokens(&consent_id).await?;
        let scopes = self.db.get_available_scopes(&consent_id).await?;
        let scope_names: Vec<_> = scopes.iter().map(|sc | sc.name.clone()).collect();
        let oidc_token = self.create_id_token_if_requested(client, consent_id, scopes).await?;
        let token_response = TokenResponse::new(access_token, refresh_token, scope_names, oidc_token);
        Ok(token_response)
    }
    
    pub async fn get_user(&self, user_id: Uuid) -> Result<User, StateError> {
        self.db.get_user(&user_id).await.map_err(|err| StateError::DatabaseError(err))
    }
    
    pub async fn update_user(&self, user: User) -> Result<User, StateError> {
        self.db.update_user(user).await.map_err(|err| StateError::DatabaseError(err))
    }
    
    pub async fn delete_user(&self, user_id: Uuid) -> Result<(), StateError> {
        self.db.delete_user(user_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_profiles_for(&self, user_id: Uuid) -> Result<Vec<Profile>, StateError> {
        self.db.get_profiles_for(&user_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_profile(&self, profile_id: Uuid) -> Result<Profile, StateError> {
        self.db.get_profile(&profile_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn update_profile(&self, profile: Profile) -> Result<Profile, StateError> {
        self.db.update_profile(profile).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn delete_profile(&self, user_id: Uuid) -> Result<(), StateError> {
        self.db.delete_profile(user_id).await.map_err(|err| StateError::DatabaseError(err))
    }
    
    pub async fn create_profile(&self, profile: NewProfile) -> Result<Profile, StateError> {
        self.db.create_profile(profile).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_access_history_for_user(&self, user_id: Uuid) -> Result<Vec<AccessHistoryBrief>, StateError> {
        self.db.get_access_history_for_user(user_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_access_history_for_consent(&self, consent_id: Uuid) -> Result<AccessHistory, StateError> {
        self.db.get_access_history_for_consent(consent_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_consent(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<ConsentFull, StateError> {
        self.db.get_consent(user_id, consent_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn revoke_consent(&self, user_id: Uuid, consent_id: Uuid) -> Result<(), StateError> {
        self.db.revoke_consent(user_id, consent_id).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn change_expiration(&self, user_id: Uuid, consent_id: Uuid, expire_after: ExpireAfter) -> Result<(), StateError> {
        self.db.change_expiration(user_id, consent_id, expire_after.days).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn edit_shared_claims(&self, user_id: Uuid, consent_id: Uuid, scopes: Vec<AcceptedScope>) -> Result<(), StateError> {
        self.db.edit_shared_claims(user_id, consent_id, scopes).await.map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn get_user_info(&self, access_token: String) -> Result<UserInfoResponse, StateError> {
        let consent_id = self.db.get_consent_from_access_token(&access_token).await?;
        let profile_id = self.db.get_profile_id_from_consent(&consent_id).await?;
        let user_id = Crypto::hash_user_id(profile_id.as_bytes(), &consent_id.to_string())?;
        let scopes = self.db.get_available_scopes(&consent_id).await?;
        let response = UserInfoResponse::new(user_id, scopes);
        Ok(response)
    }

    pub async fn delete_token(&self, token: TokenInfoRequest) -> Result<(), StateError> {
        if token.token_type.is_some() && token.token_type.unwrap() == TokenType::ID {
            return Err(StateError::NotSupported("ID token type".to_string()))
        }
        self.db.delete_token(&token.client, &token.token).await
            .map_err(|err| StateError::DatabaseError(err))
    }

    pub async fn introspect_token(&self, token: TokenInfoRequest) -> Result<IntrospectResponse, StateError> {
        match self.db.introspect_token(&token.client, &token.token, &token.token_type).await? {
            None => Ok(IntrospectResponse::inactive()),
            Some(token_info) => {
                let sub = Crypto::hash_user_id(token_info.consent.shared_profile.id.as_bytes(),
                &token_info.consent.id.to_string())?;
                let iss = env::var("ISS_NAME").expect("Failed to find ISS_NAME in .env");
                Ok(IntrospectResponse::Active(ActiveIntrospectResponse {
                    active: true,
                    client_id: token_info.client.id.clone(),
                    token_type: token_info.token.name.into(),
                    exp: token_info.expire_at.clone(),
                    iat: token_info.created_at.clone(),
                    sub,
                    aud: token_info.client.audience_name.clone(),
                    iss,
                    jti: token_info.id.clone(),
                }))
            }
        }
    }
}
