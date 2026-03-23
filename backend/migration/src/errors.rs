use thiserror::Error;

/**
Errors for data seeding
*/
#[derive(Error, Debug)]
pub enum SeedingError {
    #[error(transparent)]
    IOError(std::io::Error),
    #[error(transparent)]
    SerdeJsonError(serde_json::Error),
}