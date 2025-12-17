use std::fmt::{self, Display, Formatter};

use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use sea_orm::DbErr;

#[derive(Debug)]
pub struct AppError {
    pub message: String,
    pub status: StatusCode,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl AppError {
    pub fn new(message: impl Into<String>, status: StatusCode) -> Self {
        Self {
            message: message.into(),
            status,
        }
    }
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        self.status
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status).json(ErrorResponse {
            error: self.message.clone(),
        })
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::new(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
    }
}

impl From<std::num::ParseIntError> for AppError {
    fn from(error: std::num::ParseIntError) -> Self {
        Self::new(error.to_string(), StatusCode::BAD_REQUEST)
    }
}

impl From<DbErr> for AppError {
    fn from(error: DbErr) -> Self {
        Self::new(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
    }
}
