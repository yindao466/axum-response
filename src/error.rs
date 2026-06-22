use axum::{http::StatusCode, response::IntoResponse};

use crate::resp;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl Error {
    pub fn code(&self) -> u16 {
        match self {
            Error::Other(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
        .as_u16()
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        resp::JsonResponse::err(self).into_response()
    }
}
