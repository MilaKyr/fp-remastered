use actix_web::{http::{header::ContentType, StatusCode}, HttpResponse, ResponseError};
use redis::RedisError;
use thiserror::Error as ThisError;
use sea_orm::DbErr;
use derive_more::derive::Display;


#[derive(ThisError, Debug)]
pub enum AccessTokenError {
    // #[error("invalid_request")]
    // InvalidRequest,
    #[error("invalid_client")]
    InvalidClient,
    // #[error("unauthorized_client")]
    // UnauthorizedClient,
    // #[error("unsupported_grant_type")]
    // UnsupportedGrantType,
    // #[error("invalid_scope")]
    // InvalidScope
}

#[derive(ThisError, Debug)]
pub enum AuthRequestUserError {
    #[error("invalid_request")]
    InvalidRequest,
    // #[error("access denied")]
    // AccessDenied,
    // #[error("unsupported response type")]
    // UnsupportedResponseType,
    // #[error("invalid_scope")]
    // InvalidScope,
    // #[error("server_error")]
    // ServerError,
    // #[error("temporarily_unavailable")]
    // TemporarilyUnavailable
}


#[derive(ThisError, Debug)]
pub enum DatabaseError {
    #[error(transparent)]
    SQLError(#[from] DbErr),
    #[error(transparent)]
    RedisError(#[from] RedisError),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
    #[error("{0} not found")]
    NotFound(String),
    #[error(transparent)]
    UuidError(#[from] uuid::Error),
}

#[derive(ThisError, Debug)]
pub enum RequestError {
    #[error(transparent)]
    Auth(#[from] AuthRequestUserError),
    #[error(transparent)]
    Token(#[from] AccessTokenError)

}

#[derive(ThisError, Debug)]
pub enum UserAuthError {
    #[error("unauthorised")]
    Unauthorised,

}

#[derive(ThisError, Debug)]
pub enum StateError {
    #[error(transparent)]
    DatabaseError(#[from] DatabaseError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("password hash error")]
    PasswordHashError,
    #[error(transparent)]
    UnauthorisedUser(#[from] UserAuthError),
    #[error(transparent)]
    AuthRequestError(#[from] AuthRequestUserError),
    #[error("Failed to create a user hash")]
    HashIsNull,
    #[error("Failed to generate a token")]
    TokenGenerationError,
    #[error(transparent)]
    UuidError(#[from] uuid::Error),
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
    SessionExpired
}
impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match *self {
            ApiError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::BadClientData => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::SessionExpired => StatusCode::UNAUTHORIZED,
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
            StateError::HashIsNull => ApiError::InternalError,
            StateError::AuthRequestError(_) => ApiError::BadClientData,
            StateError::TokenGenerationError => ApiError::InternalError,
            StateError::PasswordHashError => ApiError::InternalError,
            StateError::UuidError(_) => ApiError::BadClientData,
            StateError::Request(RequestError::Token(AccessTokenError::InvalidClient)) => ApiError::Unauthorized,
            StateError::Request(_) => ApiError::BadClientData,
            StateError::UnauthorisedUser(_) => ApiError::Unauthorized,
        }
    }
}




