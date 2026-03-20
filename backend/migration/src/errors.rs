use thiserror::Error;

#[derive(Error, Debug)]
pub enum SeedingError {
    #[error(transparent)]
    IOError(std::io::Error),
    #[error(transparent)]
    SerdeJsonError(serde_json::Error),
}