use super::error::{Error, Result};
use axum::response::{IntoResponse, Response};
use hyper::StatusCode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct RespDataString(pub String);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmptyData {}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ApiResponse<T> {
    pub message: String,
    pub data: T,
}

impl<T> ApiResponse<T>
where
    T: Serialize,
{
    pub fn new(message: String, data: T) -> Self {
        Self { message, data }
    }

    pub fn ok(data: T) -> Response {
        (StatusCode::OK, Self::new("success.".to_string(), data)).into_response()
    }

    pub fn ok_with_msg(data: T, message: impl Into<String>) -> Response {
        (StatusCode::OK, Self::new(message.into(), data)).into_response()
    }

    pub fn from_result(result: Result<T>) -> Response
    where
        T: Serialize,
    {
        match result {
            Ok(data) => Self::ok(data),
            Err(err) => {
                let (status, message) = match &err {
                    Error::Message(msg) => {
                        let status = if msg.contains("not found") {
                            StatusCode::NOT_FOUND
                        } else if msg.contains("unauthorized") {
                            StatusCode::UNAUTHORIZED
                        } else if msg.contains("forbidden") {
                            StatusCode::FORBIDDEN
                        } else if msg.contains("validation") {
                            StatusCode::UNPROCESSABLE_ENTITY
                        } else {
                            StatusCode::INTERNAL_SERVER_ERROR
                        };
                        { (status, msg.clone()) }
                    }
                    Error::WithStatus(status, msg) => (*status, msg.clone()),
                };

                Self::error_response(status, message)
            }
        }
    }

    fn error_response(status: StatusCode, message: String) -> Response {
        let api_response = ApiResponse::<EmptyData> {
            message,
            data: EmptyData {},
        };
        (status, api_response).into_response()
    }
}

impl ApiResponse<EmptyData> {
    // Custom status codes
    pub fn custom(status: StatusCode, message: String) -> Response {
        let api_response = ApiResponse::<EmptyData> {
            message,
            data: EmptyData {},
        };
        (status, api_response).into_response()
    }

    // Server error (500)
    pub fn internal_server_error(message: impl Into<String>) -> Response {
        Self::error_response(StatusCode::INTERNAL_SERVER_ERROR, message.into())
    }

    // Service unavailable (503)
    pub fn service_unavailable(message: impl Into<String>) -> Response {
        Self::error_response(StatusCode::SERVICE_UNAVAILABLE, message.into())
    }

    // Unauthorized (401)
    pub fn unauthorized(message: impl Into<String>) -> Response {
        Self::error_response(StatusCode::UNAUTHORIZED, message.into())
    }
}

impl<T> IntoResponse for ApiResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        match serde_json::to_string(&self) {
            Ok(json) => (
                [
                    ("Content-Type", "application/json;charset=UTF-8"),
                    ("Access-Control-Allow-Origin", "*"),
                    ("Cache-Control", "no-cache"),
                ],
                json,
            )
                .into_response(),
            Err(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                [("Content-Type", "application/json;charset=UTF-8")],
                r#"{"message":"Failed to serialize response","data":{}}"#,
            )
                .into_response(),
        }
    }
}
