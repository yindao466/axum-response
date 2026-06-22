use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;

use crate::error;

#[derive(Serialize)]
pub struct JsonResponse<T> {
    pub code: u16,
    pub msg: String,
    pub data: T,
}

impl<T: Serialize> JsonResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            code: StatusCode::OK.as_u16(),
            msg: "OK".into(),
            data,
        }
    }
}
impl JsonResponse<()> {
    pub fn err(e: error::Error) -> Self {
        Self {
            code: e.code(),
            msg: e.to_string(),
            data: (),
        }
    }
}

impl<T: Serialize> IntoResponse for JsonResponse<T> {
    fn into_response(self) -> axum::response::Response {
        (
            StatusCode::from_u16(self.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            Json(self),
        )
            .into_response()
    }
}
