
use jwk_kit::jwk::Jwks;
use redis::aio::MultiplexedConnection;
use redis::{AsyncCommands, ExistenceCheck, SetExpiry, SetOptions};
use uuid::Uuid;
pub(crate) use crate::data_models::{Client, PKCE};
use crate::errors::DatabaseError;

const JWKS_KEY: &'static str = "jwks";
const PKCE_KEY: &'static str = "pkce";
const OPENID_KEY: &'static str = "openid";
const REDIRECT_URI_KEY: &'static str = "redirect_uri";

#[derive(Debug, Clone)]
pub struct  SSODb {
    conn: redis::Client
}

impl SSODb {
    pub fn new(conn: redis::Client) -> Self {
        Self { conn }
    }

    fn redirect_key(&self, client: &Client) -> String {
        format!("{},{}", REDIRECT_URI_KEY, client.to_string())
    }

    async fn new_connection(&self) -> Result<MultiplexedConnection, DatabaseError> {
        self.conn.get_multiplexed_async_connection().await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn get_jwks(&self) -> Result<Jwks, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let jwks: String =  conn.get(JWKS_KEY).await.map_err(|err| DatabaseError::RedisError(err))?;
        let jwks_obj: Jwks = serde_json::from_str(&jwks)?;
        Ok(jwks_obj)
    }

    pub async fn save_jwks(&self, jwks: Jwks) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        let jwks_json = serde_json::to_string_pretty(&jwks)?;
        conn.set::<_, _, ()>(JWKS_KEY, jwks_json).await.map_err(|err| DatabaseError::RedisError(err))?;
        Ok(())
    }

    pub async fn save_redirect(&self, client: &Client) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.set(client.to_string(), client.redirect_uri.to_string()).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn get_redirect(&self, client: &Client) -> Result<String, DatabaseError> {
        let key = self.redirect_key(client);
        let mut conn = self.new_connection().await?;
        let uri: String = conn.get(key).await.map_err(|err| DatabaseError::RedisError(err))?;
        Ok(uri)
    }

    pub async fn save_auth_code(&self, auth_code: &String, consent_id: Uuid) -> Result<(), DatabaseError> {
        let opts = SetOptions::default()
            .conditional_set(ExistenceCheck::NX)
            .get(true)
            .with_expiration(SetExpiry::EX(300)); // 5 min
        let mut conn = self.new_connection().await?;
        conn.set_options(auth_code, consent_id.to_string(), opts).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn get_auth_code(&self, auth_code: &String) -> Result<String, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let consent_id: String =conn.get(auth_code).await.map_err(|err| DatabaseError::RedisError(err))?;
        Ok(consent_id)
    }

    pub async fn save_nonce(&self, client: &Client, nonce: &String) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.set(client.to_string(), nonce).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn get_nonce(&self, client: &Client) -> Result<Option<String>, DatabaseError> {
        let mut conn = self.new_connection().await?;
        let nonce: Option<String> =conn.get(client.to_string()).await.map_err(|err| DatabaseError::RedisError(err))?;
        Ok(nonce)
    }

    fn pkce_key(&self, client: &Client) -> String {
        format!("{}:{}", PKCE_KEY, client.to_string())
    }

    pub async fn save_pkce(&self, client: &Client, pkce: &String) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        let key = self.pkce_key(client);
        conn.set(key, pkce).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn get_pkce(&self, client: &Client) -> Result<PKCE, DatabaseError> {
        let key = self.pkce_key(client);
        let mut conn = self.new_connection().await?;
        let pkce_op: Option<String> =conn.get(key).await.map_err(|err| DatabaseError::RedisError(err))?;
        if let Some(pkce_str) = pkce_op {
            let pkce: PKCE = serde_json::from_str(&pkce_str)?;
            return Ok(pkce)
        }
        Err(DatabaseError::NotFound("pkce".to_string()))
    }

    pub async fn save_in_openid(&self, client: &Client) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.sadd(OPENID_KEY, &client.to_string()).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn is_in_openid(&self, client: &Client) -> Result<bool, DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.sismember(OPENID_KEY, &client.to_string()).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn delete_from_openid(&self, client: &Client) -> Result<bool, DatabaseError> {
        let mut conn = self.new_connection().await?;
        conn.srem(OPENID_KEY, &client.to_string()).await.map_err(|err| DatabaseError::RedisError(err))
    }

    pub async fn delete_all_for(&self, client: &Client, auth_code: String) -> Result<(), DatabaseError> {
        let mut conn = self.new_connection().await?;
        self.delete_from_openid(client).await?;
        let redirect_key = self.redirect_key(client);
        let pkce_key = self.pkce_key(client);
        conn.del(vec![redirect_key, pkce_key, auth_code]).await.map_err(|err| DatabaseError::RedisError(err))

    }
}