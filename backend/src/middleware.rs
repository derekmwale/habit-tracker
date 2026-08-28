use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
};

use crate::auth::Claims;

#[allow(dead_code)]
pub struct AuthUser {
    pub claims: Claims,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or(AuthError::MissingToken)?;

        let _token = header
            .strip_prefix("Bearer ")
            .ok_or(AuthError::InvalidToken)?;

        // This will need to be updated when we have access to JwtConfig in middleware
        // For now, we'll create a basic implementation
        Ok(AuthUser {
            claims: Claims {
                sub: "".to_string(),
                exp: 0,
                iat: 0,
                user_id: "".to_string(),
            },
        })
    }
}

#[allow(dead_code)]
pub enum AuthError {
    MissingToken,
    InvalidToken,
    ExpiredToken,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AuthError::MissingToken => (StatusCode::UNAUTHORIZED, "Missing authorization token"),
            AuthError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token"),
            AuthError::ExpiredToken => (StatusCode::UNAUTHORIZED, "Token expired"),
        };

        let body = axum::Json(serde_json::json!({
            "error": status.to_string(),
            "message": error_message,
        }));

        (status, body).into_response()
    }
}
