use actix_web::{
    http::{header::ContentType, StatusCode},
    HttpResponse, ResponseError,
};
use derive_more::derive::Display;
use std::env;
use thiserror::Error as ThisError;

/**
SSO errors
*/
#[derive(ThisError, Debug)]
pub enum SSOError {
    #[error("invalid_client")]
    InvalidClient,
    #[error("invalid_scope")]
    InvalidScope,
    #[error("invalid_request")]
    InvalidRequest,
    #[error("invalid_grant")]
    InvalidGrant,
    #[error("access denied")]
    AccessDenied,
    #[error("unsupported response type")]
    UnsupportedResponseType,
    #[error("unsupported_grant_type")]
    UnsupportedGrantType,
    #[error("unauthorized_client")]
    UnauthorizedClient,
    #[error("internal server error")]
    InternalError,
    #[error("registration parameter not supported")]
    RegistrationNotSupported,
    #[error("login required")]
    LoginRequired,
    #[error("request not supported")]
    RequestNotSupported,
    #[error("request uri not supported")]
    RequestUriNotSupported,
}

/**
Database errors
*/
#[derive(ThisError, Debug)]
pub enum DatabaseError {
    #[error(transparent)]
    SQLError(#[from] sea_orm::DbErr),
    #[error(transparent)]
    RedisError(#[from] redis::RedisError),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
    #[error("{0} not found")]
    NotFound(String),
    #[error(transparent)]
    UuidError(#[from] uuid::Error),
    #[error("failed to {0}")]
    FailedQuery(String),
    #[error(transparent)]
    TimeRangeError(#[from] time::error::ComponentRange),
    #[error("failed to save jwt: {0}")]
    JwtError(#[from] JwtError),
    #[error("time error")]
    TimeError,
}

/**
Request errors
*/
#[derive(ThisError, Debug)]
pub enum RequestError {
    #[error(transparent)]
    Sso(#[from] SSOError),
    #[error("unauthorised")]
    Unauthorised,
    #[error("user already exists")]
    UserAlreadyRegistered,
}

/**
JWT errors
*/
#[derive(ThisError, Debug)]
pub enum JwtError {
    #[error(transparent)]
    JwkError(#[from] jwk_kit::error::JwkError),
    #[error("Failed to get current directory")]
    PathError(#[from] std::io::Error),
    #[error(transparent)]
    JsonWebTokenError(#[from] jsonwebtoken::errors::Error),
    #[error("Key type is unknown. Currently available RSA and ECDSA")]
    UnknownKeyType,
    #[error("Missing kid")]
    MissingKid,
    #[error("Failed to create a directory")]
    CreateDirectoryFailed,
}

/**
AppState errors
*/
#[derive(ThisError, Debug)]
pub enum StateError {
    #[error(transparent)]
    DatabaseError(#[from] DatabaseError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("password hash error")]
    PasswordHashError(argon2::password_hash::Error),
    #[error("Failed to create a user hash")]
    HashIsNull,
    #[error(transparent)]
    UuidError(#[from] uuid::Error),
    #[error(transparent)]
    EnvError(#[from] env::VarError),
    #[error(transparent)]
    ParsingError(#[from] std::num::ParseIntError),
    #[error("Failed to construct a timestamp")]
    TimestampError,
    #[error(transparent)]
    JwtError(#[from] JwtError),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
    #[error(transparent)]
    OtpError(#[from] totp_rs::TotpUrlError),
    #[error(transparent)]
    OtpSecretError(#[from] totp_rs::SecretParseError),
    #[error("OTP verification failed")]
    OtpFailed,
    #[error("OTP failed: {0}")]
    OtpTimeError(#[from] std::time::SystemTimeError),
    #[error("Mail failed: {0}")]
    MailError(#[from] reqwest::Error),
    #[error("Already exists")]
    AlreadyExists,
    #[error("File parsing error")]
    IOError(#[from] std::io::Error),
}

/**
Token endpoint errors
*/
#[derive(Debug, Display, derive_more::derive::Error)]
pub enum TokenError {
    #[display("invalid_request")]
    InvalidRequest,
    #[display("invalid_client")]
    InvalidClient,
    #[display("invalid_grant")]
    InvalidGrant,
    #[display("unsupported_grant_type")]
    UnsupportedGrantType,
    #[display("invalid_scope")]
    InvalidScope,
    #[display("unsupported_token_type")]
    UnsupportedTokenType,
    #[display("server_error")]
    ServerError,
}

impl ResponseError for TokenError {
    fn status_code(&self) -> StatusCode {
        match *self {
            TokenError::InvalidRequest
            | TokenError::InvalidGrant
            | TokenError::UnsupportedGrantType
            | TokenError::InvalidScope
            | TokenError::UnsupportedTokenType => StatusCode::BAD_REQUEST,
            TokenError::InvalidClient => StatusCode::UNAUTHORIZED,
            TokenError::ServerError => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .insert_header(ContentType::html())
            .body(self.to_string())
    }
}

/**
API errors
*/
#[derive(Debug, Display, derive_more::derive::Error)]
pub enum ApiError {
    #[display("internal error")]
    InternalError,

    #[display("not found")]
    NotFound,

    #[display("bad request")]
    BadClientData,

    #[display("unauthorized")]
    Unauthorized,

    #[display("already registered")]
    AlreadyRegistered,

    #[display("forbidden")]
    Forbidden,
}
impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match *self {
            ApiError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::BadClientData => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::AlreadyRegistered => StatusCode::CONFLICT,
            ApiError::Forbidden => StatusCode::FORBIDDEN,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .insert_header(ContentType::html())
            .body(self.to_string())
    }
}

/**
Converts state error to api errors
*/
impl From<StateError> for ApiError {
    fn from(value: StateError) -> Self {
        match value {
            StateError::DatabaseError(DatabaseError::NotFound(_)) => ApiError::NotFound,
            StateError::DatabaseError(_) => ApiError::InternalError,
            StateError::HashIsNull | StateError::TimestampError => ApiError::InternalError,
            StateError::PasswordHashError(_) => ApiError::InternalError,
            StateError::MailError(_) => ApiError::InternalError,
            StateError::OtpError(_) => ApiError::InternalError,
            StateError::OtpSecretError(_) => ApiError::InternalError,
            StateError::SerdeError(_) => ApiError::InternalError,
            StateError::UuidError(_) => ApiError::BadClientData,
            StateError::Request(RequestError::Unauthorised) => ApiError::Unauthorized,
            StateError::Request(RequestError::UserAlreadyRegistered) => {
                ApiError::AlreadyRegistered
            }
            StateError::Request(RequestError::Sso(SSOError::UnauthorizedClient)) => {
                ApiError::Unauthorized
            }
            StateError::Request(RequestError::Sso(SSOError::InvalidClient)) => {
                ApiError::Unauthorized
            }
            StateError::Request(_) => ApiError::BadClientData,
            StateError::EnvError(_) => ApiError::InternalError,
            StateError::ParsingError(_) => ApiError::InternalError,
            StateError::JwtError(_) => ApiError::InternalError,
            StateError::OtpFailed => ApiError::Forbidden,
            StateError::OtpTimeError(_) => ApiError::Forbidden,
            StateError::AlreadyExists => ApiError::AlreadyRegistered,
            StateError::IOError(_) => ApiError::InternalError,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::thread::sleep;
    use std::time::{Duration, SystemTime};
    use super::*;
    use sea_orm::DbErr;
    use crate::errors::StateError::OtpTimeError;

    #[test]
    fn test_api_error_server() {
        let err = ApiError::InternalError;
        assert_eq!(err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_api_error_client_data() {
        let err = ApiError::BadClientData;
        assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_api_error_unauthorized() {
        let err = ApiError::Unauthorized;
        assert_eq!(err.status_code(), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn test_api_error_response_unauthorized() {
        let err = ApiError::Unauthorized;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"unauthorized\"))"
        );
    }

    #[test]
    fn test_api_error_response_bad_request() {
        let err = ApiError::BadClientData;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"bad request\"))"
        );
    }

    #[test]
    fn test_api_error_response_server() {
        let err = ApiError::InternalError;
        let response = err.error_response();
        assert!(response.status().is_server_error());
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"internal error\"))"
        );
    }

    #[test]
    fn test_api_error_not_found() {
        let err = ApiError::NotFound;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"not found\"))"
        );
    }

    #[test]
    fn test_api_error_already_registered() {
        let err = ApiError::AlreadyRegistered;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"already registered\"))"
        );
    }

    #[test]
    fn test_api_error_forbidden() {
        let err = ApiError::Forbidden;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"forbidden\"))"
        );
    }


    #[test]
    fn test_token_error_server() {
        let err = TokenError::ServerError;
        let response = err.error_response();
        assert!(response.status().is_server_error());
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"server_error\"))"
        );
    }

    #[test]
    fn test_token_error_invalid_request() {
        let err = TokenError::InvalidRequest;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"invalid_request\"))"
        );
    }

    #[test]
    fn test_token_error_invalid_client() {
        let err = TokenError::InvalidClient;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"invalid_client\"))"
        );
    }

    #[test]
    fn test_token_error_invalid_grant() {
        let err = TokenError::InvalidGrant;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"invalid_grant\"))"
        );
    }

    #[test]
    fn test_token_error_unsupported_token() {
        let err = TokenError::UnsupportedTokenType;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"unsupported_token_type\"))"
        );
    }

    #[test]
    fn test_token_error_invalid_scope() {
        let err = TokenError::InvalidScope;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"invalid_scope\"))"
        );
    }

    #[test]
    fn test_token_error_unsupported_grant() {
        let err = TokenError::UnsupportedGrantType;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            format!("{:?}", response.body()),
            "BoxBody(Bytes(b\"unsupported_grant_type\"))"
        );
    }

    #[test]
    fn test_state_error_to_api_error_sql_error() {
        let state_err =
            StateError::DatabaseError(DatabaseError::SQLError(DbErr::UpdateGetPrimaryKey));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_error_to_api_error_not_found_error() {
        let state_err = StateError::DatabaseError(DatabaseError::NotFound("test".to_string()));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::NotFound.to_string());
    }

    #[test]
    fn test_state_error_to_api_error_hash_error() {
        let state_err = StateError::PasswordHashError(argon2::password_hash::Error::Crypto);
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_error_to_api_error_null_hash_error() {
        let state_err = StateError::HashIsNull;
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_error_to_api_unauth_req_error() {
        let state_err = StateError::Request(RequestError::Unauthorised);
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::Unauthorized.to_string());
    }

    #[test]
    fn test_state_error_to_api_invalid_client_error() {
        let state_err = StateError::Request(RequestError::Sso(SSOError::InvalidClient));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::Unauthorized.to_string());
    }

    #[test]
    fn test_state_error_to_api_invalid_scope_error() {
        let state_err = StateError::Request(RequestError::Sso(SSOError::InvalidScope));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::BadClientData.to_string());
    }

    #[test]
    fn test_state_error_to_api_invalid_req_error() {
        let state_err = StateError::Request(RequestError::Sso(SSOError::InvalidRequest));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::BadClientData.to_string());
    }

    #[test]
    fn test_state_error_to_api_unauth_client_error() {
        let state_err = StateError::Request(RequestError::Sso(SSOError::UnauthorizedClient));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::Unauthorized.to_string());
    }

    #[test]
    fn test_state_env_error() {
        let state_err = StateError::EnvError(env::VarError::NotPresent);
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_parse_int_error() {
        let state_err = "0a1".parse::<i32>().map_err(|err| StateError::ParsingError(err));
        let api_error: ApiError = state_err.err().unwrap().into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_jwt_error() {
        let state_err = StateError::JwtError(JwtError::UnknownKeyType);
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_otp_failed_error() {
        let state_err = StateError::OtpFailed;
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::Forbidden.to_string());
    }

    #[test]
    fn test_state_otp_time_error() {
        let sys_time = SystemTime::now();
        sleep(Duration::from_secs(1));
        let new_sys_time = SystemTime::now();
        let error = sys_time.duration_since(new_sys_time).map_err(|err| OtpTimeError(err));
        let api_error: ApiError = error.err().unwrap().into();
        assert_eq!(api_error.to_string(), ApiError::Forbidden.to_string());
    }

    #[test]
    fn test_state_exists_error() {
        let error = StateError::AlreadyExists;
        let api_error: ApiError = error.into();
        assert_eq!(api_error.to_string(), ApiError::AlreadyRegistered.to_string());
    }

    #[test]
    fn test_state_io_error() {
        let error = StateError::IOError(std::io::Error::last_os_error());
        let api_error: ApiError = error.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_otp_error() {
        let error = StateError::OtpError(totp_rs::TotpUrlError::SecretSize(12));
        let api_error: ApiError = error.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_otp_secret_error() {
        let error = StateError::OtpSecretError(totp_rs::SecretParseError::ParseBase32);
        let api_error: ApiError = error.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }


}
