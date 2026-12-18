use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// Bentuk response JSON yang seragam untuk seluruh endpoint.
///
/// ```json
/// { "success": true, "message": "Login berhasil", "data": { "token": "..." } }
/// ```
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    #[serde(skip)]
    status: StatusCode,
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    /// Response dengan status code, flag `success`, dan data opsional.
    pub fn new(
        status: StatusCode,
        success: bool,
        message: impl Into<String>,
        data: Option<T>,
    ) -> Self {
        Self {
            status,
            success,
            message: message.into(),
            data,
        }
    }

    /// Response sukses dengan data.
    pub fn success(status: StatusCode, message: impl Into<String>, data: T) -> Self {
        Self::new(status, true, message, Some(data))
    }

    /// `201 Created` beserta data.
    pub fn created(message: impl Into<String>, data: T) -> Self {
        Self::success(StatusCode::CREATED, message, data)
    }

    /// Response gagal tanpa data.
    pub fn error(status: StatusCode, message: impl Into<String>) -> Self {
        Self::new(status, false, message, None)
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::error(StatusCode::BAD_REQUEST, message)
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::error(StatusCode::UNAUTHORIZED, message)
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}
