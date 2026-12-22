//! One error type. Messages are for the person reading them and never repeat what they typed.
use axum::{Json, http::StatusCode, response::{IntoResponse, Response}};
use coord_core::types::ApiError;

pub type Res<T> = Result<T, Fail>;

#[derive(Debug)]
pub struct Fail {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub field: Option<&'static str>,
}

impl Fail {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into(), field: None }
    }
    /// The request can't be right. Point at the field.
    pub fn field(field: &'static str, message: impl Into<String>) -> Self {
        Self { field: Some(field), ..Self::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid", message) }
    }
    /// The request is fine, but not in the current state.
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, "conflict", message)
    }
    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", "That isn't here any more.")
    }
    pub fn signed_out() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "signed_out", "Please sign in again.")
    }
    pub fn forbidden() -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", "Your role can't do this. A studio owner can change that.")
    }
    /// Logs what broke, never what it held.
    pub fn internal(what: &'static str, kind: impl std::fmt::Display) -> Self {
        eprintln!("error {what}: {kind}");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Something went wrong on our side. Nothing was saved.")
    }
}

impl From<rusqlite::Error> for Fail {
    fn from(e: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode::ConstraintViolation;
        match &e {
            rusqlite::Error::QueryReturnedNoRows => Self::not_found(),
            rusqlite::Error::SqliteFailure(f, _) if f.code == ConstraintViolation => {
                eprintln!("constraint {}", f.extended_code);
                Self::conflict("That clashes with something already saved.")
            }
            _ => Self::internal("database", &e),
        }
    }
}

impl IntoResponse for Fail {
    fn into_response(self) -> Response {
        let body = ApiError { code: self.code.into(), message: self.message, field: self.field.map(Into::into) };
        (self.status, Json(body)).into_response()
    }
}
