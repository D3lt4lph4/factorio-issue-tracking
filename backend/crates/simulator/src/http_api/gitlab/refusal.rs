use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Answers 404, as GitLab does, and writes the reason on standard error: the answer does not tell it.
pub fn not_found(reason: &str) -> Response {
    eprintln!("factory-simulator: answered 404: {reason}");
    StatusCode::NOT_FOUND.into_response()
}

/// Answers 400 with a message, and writes the reason with the values involved on standard error.
pub fn bad_request(answered_message: &'static str, reason: &str) -> Response {
    eprintln!("factory-simulator: answered 400: {reason}");
    (StatusCode::BAD_REQUEST, answered_message).into_response()
}
