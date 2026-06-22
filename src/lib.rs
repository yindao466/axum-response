pub mod error;
pub mod handler;
pub mod model;
pub mod resp;

pub type Result<T> = std::result::Result<T, error::Error>;
