use config::{Config, FileFormat};
use serde::{Deserialize, Serialize};
use serde_with::DurationSeconds;
use std::time::Duration;
use url::Url;
use std::env::var;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub application: ApplicationSettings,
    pub sql_database: PostgresSettings,
    pub redis: RedisSettings,
    pub sso: SsoSettings,
    pub email_service: EmailSettings,
}

impl Settings {
    pub fn test() -> Self {
        Self {
            application: Default::default(),
            sql_database: Default::default(),
            redis: Default::default(),
            sso: Default::default(),
            email_service: EmailSettings {
                api_key: "".to_string(),
                send_url: Url::parse("http://test.com").unwrap(),
                from: "".to_string(),
                name: "".to_string(),
                templates: Default::default(),
            },
        }
    }
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct PostgresSettings {
    username: String,
    host: String,
    port: u16,
    database: String,
    password: String,
}

impl PostgresSettings {
    pub fn db_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username,
            self.password,
            self.host,
            self.port,
            self.database
        )
    }
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct SsoSettings {
    pub iss: String,
    pub frontend_url: String,
    pub backend_url: String,
    #[serde_as(as = "DurationSeconds<u64>")]
    pub id_token_expiration_sec: Duration,
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct RedisSettings {
    host: String,
    port: u16,
    password: Option<String>,
    #[serde_as(as = "DurationSeconds<u64>")]
    pub expiration_sec: Duration,
    pub pool_max_size: usize,
}

impl RedisSettings {
    pub fn db_url(&self) -> String {
        format!(
            "redis://:{}@{}:{}",
            self.password.clone().unwrap_or_default(),
            self.host,
            self.port
        )
    }
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
pub struct EmailSettings {
    pub api_key: String,
    pub send_url: Url,
    pub from: String,
    pub name: String,
    pub templates: TemplateSettings
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateSettings {
    pub business: BusinessTemplateSettings,
    pub user: UserTemplateSettings,
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct BusinessTemplateSettings {
    pub login: String,
    pub welcome: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct UserTemplateSettings {
    pub welcome: String,
    pub consent: String,
    pub email_change: String,
}

#[serde_with::serde_as]
#[derive(Deserialize, Serialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplicationSettings {
    pub host: String,
    pub port: u16,
    pub keep_alive: u64,
}

pub fn get_env() -> Environment {
    let environment: Environment = var("APP_ENVIRONMENT")
        .unwrap_or_else(|_| "dev".into())
        .try_into()
        .expect("Failed to parse APP_ENVIRONMENT.");
    environment
}

pub fn get_configuration() -> Result<Settings, config::ConfigError> {
    let environment = get_env();
    let second_source = format!("config/{}", environment.as_str());
    let settings = Config::builder()
        .add_source(config::File::new("config/base", FileFormat::Yaml))
        .add_source(config::File::new(&second_source, FileFormat::Yaml))
        .build()?;
    settings.try_deserialize::<Settings>()
}

#[derive(Debug, Eq, PartialEq)]
pub enum Environment {
    Dev,
    LocalProd,
}

impl Environment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Environment::Dev => "dev",
            Environment::LocalProd => "local_prod",
        }
    }
}

impl TryFrom<String> for Environment {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.to_lowercase().as_str() {
            "dev" => Ok(Self::Dev),
            "local_prod" => Ok(Self::LocalProd),
            other => Err(format!(
                "{other} is not a supported environment. Use either `dev` or `local_prod`."
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_configuration_default_works() {
        let configs = get_configuration();
        assert!(configs.is_ok());
        let configs = configs.unwrap();

        assert_eq!(configs.application.host, "127.0.0.1".to_string());
        assert_eq!(configs.application.port, 8000);
        assert_eq!(configs.sql_database.db_url(), "postgres://postgres:password@127.0.0.1:5432/postgres".to_string());
        assert_eq!(configs.redis.db_url(), "redis://:mjdf89d5hHHFcsCE3@127.0.0.1:6379".to_string());
    }

    #[test]
    fn local_environment_from_string_works() {
        let environment = Environment::try_from("dev".to_string());
        assert!(environment.is_ok());
        assert_eq!(environment.unwrap(), Environment::Dev);
    }

    #[test]
    fn production_environment_from_string_works() {
        let environment = Environment::try_from("local_prod".to_string());
        assert!(environment.is_ok());
        assert_eq!(environment.unwrap(), Environment::LocalProd);
    }

    #[test]
    fn environment_unrecognized_fails() {
        let environment = Environment::try_from("unknown".to_string());
        assert!(environment.is_err());
        assert_eq!(
            environment.map_err(|e| e).err().unwrap(),
            "unknown is not a supported environment. Use either `dev` or `prod`.".to_string()
        );
    }

    #[test]
    fn environment_as_str_works() {
        assert_eq!(Environment::Dev.as_str(), "dev");
        assert_eq!(Environment::LocalProd.as_str(), "local_prod");
    }

    #[test]
    fn test_test_settings_work() {
        let expected = Settings {
            application: Default::default(),
            sql_database: Default::default(),
            redis: Default::default(),
            sso: Default::default(),
            email_service: EmailSettings {
                api_key: "".to_string(),
                send_url: Url::parse("http://test.com").unwrap(),
                from: "".to_string(),
                name: "".to_string(),
                templates: Default::default(),
            },
        };
        let result = Settings::test();
        assert_eq!(expected, result);
    }

}