use std::env;

use actix_web::{http::{header::ContentType, StatusCode}, HttpResponse, ResponseError};
use thiserror::Error as ThisError;
use derive_more::derive::Display;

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
    // #[error("access denied")]
    // AccessDenied,
    // #[error("unsupported response type")]
    // UnsupportedResponseType,
    #[error("unsupported_grant_type")]
    UnsupportedGrantType,
    #[error("unauthorized_client")]
    UnauthorizedClient,
}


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
    #[error("Failed saving jwt: {0}")]
    JwtError(#[from] JwtError)
}

#[derive(ThisError, Debug)]
pub enum RequestError {
    #[error(transparent)]
    Sso(#[from] SSOError),
    #[error("unauthorised")]
    Unauthorised,
    #[error("user already exists")]
    UserAlreadyRegistered,
}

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
}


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
    #[error("Failed to generate a token")]
    TokenGenerationError,
    #[error(transparent)]
    UuidError(#[from] uuid::Error),
    #[error("{0} not supported")]
    NotSupported(String),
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

}



#[derive(Debug, Display, derive_more::derive::Error)]
pub enum ApiError {
    #[display("internal error")]
    InternalError,

    #[display("bad request")]
    BadClientData,

    #[display("unauthorized")]
    Unauthorized,

    #[display("session expired")]
    SessionExpired,

    #[display("already registered")]
    UserAlreadyRegistered,
}
impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match *self {
            ApiError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::BadClientData => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::SessionExpired => StatusCode::UNAUTHORIZED,
            ApiError::UserAlreadyRegistered => StatusCode::CONFLICT,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .insert_header(ContentType::html())
            .body(self.to_string())
    }
}


impl From<StateError> for ApiError {
    fn from(value: StateError) -> Self {
        match value {
            StateError::DatabaseError(_) => ApiError::InternalError,
            StateError::HashIsNull |
                StateError::TokenGenerationError |
                StateError::TimestampError => ApiError::InternalError,
            StateError::PasswordHashError(_) => ApiError::InternalError,
            StateError::UuidError(_) => ApiError::BadClientData,
            StateError::Request(RequestError::Unauthorised) => ApiError::Unauthorized,
            StateError::Request(RequestError::UserAlreadyRegistered) => ApiError::UserAlreadyRegistered,
            StateError::Request(RequestError::Sso(SSOError::UnauthorizedClient)) => ApiError::Unauthorized,
            StateError::Request(RequestError::Sso(SSOError::InvalidClient)) => ApiError::Unauthorized,
            StateError::Request(_) => ApiError::BadClientData,
            StateError::NotSupported(_) => ApiError::BadClientData,
            StateError::EnvError(_) => ApiError::InternalError,
            StateError::ParsingError(_) => ApiError::InternalError,
            StateError::JwtError(_) => ApiError::InternalError,
            StateError::SerdeError(_) => ApiError::InternalError,
        }
    }
}

#[cfg(test)]
mod tests {
    use sea_orm::DbErr;
    use super::*;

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
    fn test_api_error_session_expired() {
        let err = ApiError::SessionExpired;
        assert_eq!(err.status_code(), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn test_api_error_response_expired() {
        let err = ApiError::SessionExpired;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(format!("{:?}", response.body()), "BoxBody(Bytes(b\"session expired\"))");
    }

    #[test]
    fn test_api_error_response_unauthorized() {
        let err = ApiError::Unauthorized;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!( format!("{:?}", response.body()), "BoxBody(Bytes(b\"unauthorized\"))");
    }

    #[test]
    fn test_api_error_response_bad_request() {
        let err = ApiError::BadClientData;
        let response = err.error_response();
        assert!(response.status().is_client_error());
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!( format!("{:?}", response.body()), "BoxBody(Bytes(b\"bad request\"))");
    }

    #[test]
    fn test_api_error_response_server() {
        let err = ApiError::InternalError;
        let response = err.error_response();
        assert!(response.status().is_server_error());
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!( format!("{:?}", response.body()), "BoxBody(Bytes(b\"internal error\"))");
    }

    #[test]
    fn test_state_error_to_api_error_sql_error() {
        let state_err = StateError::DatabaseError(DatabaseError::SQLError(DbErr::UpdateGetPrimaryKey));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
    }

    #[test]
    fn test_state_error_to_api_error_not_found_error() {
        let state_err = StateError::DatabaseError(DatabaseError::NotFound("test".to_string()));
        let api_error: ApiError = state_err.into();
        assert_eq!(api_error.to_string(), ApiError::InternalError.to_string());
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
    fn test_state_error_to_api_error_token_gen_error() {
        let state_err = StateError::TokenGenerationError;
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
}
