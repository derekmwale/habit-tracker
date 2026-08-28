use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{hash_password, verify_password},
    db,
    error::AppError,
    models::{AuthResponse, LoginRequest, RegisterRequest, UserResponse},
    AppState,
};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    // Validate input
    if payload.username.is_empty() || payload.email.is_empty() || payload.password.len() < 6 {
        return Err(AppError::ValidationError(
            "Invalid input. Password must be at least 6 characters.".to_string(),
        ));
    }

    // Check if user already exists
    if let Ok(Some(_)) = db::get_user_by_email(&state.pool, &payload.email).await {
        return Err(AppError::UserAlreadyExists);
    }

    // Hash password
    let password_hash = hash_password(&payload.password)
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    // Create user
    let user_id = Uuid::new_v4().to_string();
    db::create_user(&state.pool, &user_id, &payload.username, &payload.email, &password_hash)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Generate token
    let token = state.jwt_config
        .generate_token(&user_id, &payload.email)
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    let response = AuthResponse {
        token,
        user: UserResponse {
            id: user_id,
            username: payload.username,
            email: payload.email,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
    };

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    // Get user
    let user = db::get_user_by_email(&state.pool, &payload.email)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::InvalidCredentials)?;

    // Verify password
    let is_valid = verify_password(&payload.password, &user.password_hash)
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    if !is_valid {
        return Err(AppError::InvalidCredentials);
    }

    // Generate token
    let token = state.jwt_config
        .generate_token(&user.id, &user.email)
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    let response = AuthResponse {
        token,
        user: UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        },
    };

    Ok(Json(response))
}

pub async fn get_profile(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<UserResponse>, AppError> {
    let user = db::get_user_by_id(&state.pool, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::UserNotFound)?;

    Ok(Json(UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    }))
}
