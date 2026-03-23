pub(crate) use crate::data_models::{Client, PKCE};
use crate::data_models::{KeyType, ScopeType};
use crate::errors::{DatabaseError, JwtError};
use jwk_kit::jwk::Jwks;
use redis::aio::MultiplexedConnection;
use redis::{AsyncCommands, ExistenceCheck, SetExpiry, SetOptions};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use uuid::Uuid;

const JWKS_EXPIRATION_SEC: u64 = 86400;
const JWKS_KEY: &'static str = "jwks";
const OLD_JWKS_KEY: &'static str = "old_jwks";
const JWK_KID_KEY: &'static str = "jwk_kid";

const USED_CRED: &'static str = "used_credentials";

const LOGIN_CODE: &'static str = "login_code";

/**
Database for Redis communication
*/
#[derive(Debug, Clone)]
pub struct SSODb {
    conn: redis::Client,
}

impl SSODb {
    /// Creates new SSODb
    pub fn new(conn: redis::Client) -> Self {
        Self { conn }
    }

    /// Returns new connection to redis DB
    async fn new_connection(&self) -> Result<MultiplexedConnection, DatabaseError> {
        self.conn
            .get_multiplexed_async_connection()
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Saves registration temporarily with token as a key
    pub async fn save_temporary_registration(&self, token: &String, registration: String) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.set::<_, _, ()>(token.clone(), registration).await?;
        Ok(())
    }

    /// Gets user's registration
    pub async fn get_temporary_registered(&self, token: &String) -> Result<String, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let registration: Option<String> = conn.get_del(token.clone()).await?;
        registration.ok_or(DatabaseError::NotFound("No one registered".to_string()))
    }


    /// Gets JWKS
    pub async fn get_jwks(&self) -> Result<Jwks, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let jwks: (String, String) = conn.mget(&[JWKS_KEY, OLD_JWKS_KEY]).await?;
        let mut current_jwks: Jwks = serde_json::from_str(&jwks.0)?;
        let old_jwks: Jwks = serde_json::from_str(&jwks.1)?;
        current_jwks.keys.extend(old_jwks.keys);
        Ok(current_jwks)
    }

    /// Saves JWKS and their KIDs
    /// Creates 3 key-value pairs
    /// 1. Saves JWKS under their respective KIDs
    /// 2. Gets current JWKS and resaves them as OLD_JWKS
    /// 3. Saves new set of JWKS
    pub async fn save_jwks(&self, jwks: Jwks) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        let jwks_json = serde_json::to_string_pretty(&jwks)?;
        for jwk in jwks.keys.iter() {
            let kid = jwk.kid.as_ref().ok_or(JwtError::MissingKid)?;
            let key_type = KeyType::try_from(jwk)?;
            conn.hset::<&str, &str, &str, ()>(&JWK_KID_KEY, &key_type.to_string(), kid)
                .await?;
        }
        let value: Option<String> = conn
            .getset(JWKS_KEY, jwks_json)
            .await
            .map_err(|err| DatabaseError::RedisError(err))?;
        if let Some(keys) = value {
                conn.set_ex::<_, _, ()>(&OLD_JWKS_KEY, keys, JWKS_EXPIRATION_SEC)
                    .await
                    .map_err(|err| DatabaseError::RedisError(err))?;
        }
        Ok(())
    }

    /// Returns JWKS and their respective KIDs
    pub async fn get_jwks_kids(&self) -> Result<HashMap<KeyType, String>, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let res: Vec<String> = conn.hgetall(JWK_KID_KEY).await?;
        let mut kids = HashMap::new();
        let mut i = 0;
        let n = res.len();
        while i < n {
            let key_type = KeyType::from_str(&res[i])?;
            kids.insert(key_type, res[i + 1].clone());
            i += 2;
        }
        Ok(kids)
    }

    /// Gets redirect URI the RP used during authorise request
    pub async fn get_redirect(&self, client: &Client) -> Result<Option<String>, DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.hget(client.id.to_string(), "redirect_uri")
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Saves authentication code for 5 minutes
    pub async fn save_auth_code(
        &self,
        auth_code: &String,
        consent_id: Uuid,
    ) -> Result<(), DatabaseError> {
        let opts = SetOptions::default()
            .conditional_set(ExistenceCheck::NX)
            .with_expiration(SetExpiry::EX(300)); // 5 min
        let mut conn = self.new_connection().await?;
        conn.set_options(auth_code, consent_id.to_string(), opts)
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Gets authentication code
    pub async fn get_auth_code(&self, auth_code: &String) -> Result<String, DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.get(auth_code)
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Gets nonce value used in authorise request
    pub async fn get_nonce(&self, client: &Client) -> Result<Option<String>, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let res: Option<String> = conn
            .hget(client.id.to_string(), "nonce".to_string())
            .await
            .map_err(|err| DatabaseError::RedisError(err))?;
        Ok(res)
    }

    /// Gets PKCE used in authorise request
    pub async fn get_pkce(&self, client: &Client) -> Result<PKCE, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let pkce_op: Option<String> = conn
            .hget(client.id.to_string(), "pkce".to_string())
            .await
            .map_err(|err| DatabaseError::RedisError(err))?;
        if let Some(pkce_str) = pkce_op {
            let pkce: PKCE = serde_json::from_str(&pkce_str)?;
            return Ok(pkce);
        }
        Err(DatabaseError::NotFound("pkce".to_string()))
    }

    /// Saves autholrisation request
    pub async fn save_auth_req(
        &self,
        client_id: &Uuid,
        params: Vec<(String, String)>,
    ) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.hset_multiple(client_id.to_string(), &params)
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Returns bool if the ID token was requested
    pub async fn is_in_openid(&self, client: &Client) -> Result<bool, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let res: String = conn
            .hget(client.id.to_string(), "is_open_id".to_string())
            .await
            .map_err(|err| DatabaseError::RedisError(err))?;
        serde_json::from_str::<bool>(&res).map_err(DatabaseError::from)
    }

    /// Deletes all data associated with the RP
    pub async fn delete_all_for(
        &self,
        client: &Client,
        auth_code: String,
    ) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.del(vec![client.to_string(), auth_code])
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Saves used credentials for 15 minutes
    pub async fn save_used_credentials(
        &self,
        consent_id: &Uuid,
        data: &String,
    ) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        let key = format!("{}:{}", USED_CRED, data.to_string());
        let options = SetOptions::default().with_expiration(SetExpiry::EX(60 * 60 * 15));
        conn.set_options(
            key,
            consent_id.to_string(),
            options,
        )
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Returns credentials
    pub async fn used_credentials(&self, data: &String) -> Result<Option<String>, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let key = format!("{}:{}",USED_CRED, data.to_string());
        conn.get(key)
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }
    /// Gets scopes associated with authorise request
    pub async fn get_scopes(&self, client: &Client) -> Result<HashSet<ScopeType>, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let scope: String = conn
            .hget(client.id.to_string(), "scope".to_string())
            .await
            .map_err(|err| DatabaseError::RedisError(err))?;
        let mut to_return = HashSet::new();
        for sc in scope.split_ascii_whitespace() {
            to_return.insert(
                ScopeType::from_str(sc).map_err(|_| DatabaseError::NotFound(sc.to_string()))?,
            );
        }
        Ok(to_return)
    }

    /// Saves RP's login code for 5 minutes
    pub async fn save_login_code(&self, email: &String, code: &String) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        let opts = SetOptions::default()
            .with_expiration(SetExpiry::EX(300)); // 5 min
        let key = format!("{}:{}", LOGIN_CODE, email.to_string());
        conn.set_options(key, code.to_string(), opts)
            .await
            .map_err(|err| DatabaseError::RedisError(err))
    }

    /// Gets RP's login code
    pub async fn get_login_code(&self, email: &String) -> Result<String, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let key = format!("{}:{}", LOGIN_CODE, email.to_string());
        let code: Option<String> = conn.get(key).await.map_err(|err| DatabaseError::RedisError(err))?;
        code.ok_or_else(|| DatabaseError::NotFound(email.to_string()))
    }
}
