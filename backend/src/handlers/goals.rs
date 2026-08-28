use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::NaiveDate;
use uuid::Uuid;

use crate::{
    db,
    error::AppError,
    models::{CreateGoalRequest, Goal},
    AppState,
};

pub async fn create_goal(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
    Json(payload): Json<CreateGoalRequest>,
) -> Result<(StatusCode, Json<Goal>), AppError> {
    // Validate input
    if !["daily", "weekly", "monthly"].contains(&payload.goal_type.as_str()) {
        return Err(AppError::ValidationError(
            "Goal type must be daily, weekly, or monthly".to_string(),
        ));
    }

    if payload.target_value <= 0 {
        return Err(AppError::ValidationError(
            "Target value must be greater than 0".to_string(),
        ));
    }

    // Verify dates are valid
    NaiveDate::parse_from_str(&payload.period_start, "%Y-%m-%d")
        .map_err(|_| AppError::ValidationError("Invalid start date format".to_string()))?;
    let _end_date = NaiveDate::parse_from_str(&payload.period_end, "%Y-%m-%d")
        .map_err(|_| AppError::ValidationError("Invalid end date format".to_string()))?;

    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Create goal
    let goal_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    db::create_goal(
        &state.pool,
        &goal_id,
        &habit_id,
        &user_id,
        &payload.goal_type,
        payload.target_value,
        &payload.period_start,
        &payload.period_end,
    )
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let goal = Goal {
        id: goal_id,
        habit_id,
        user_id,
        goal_type: payload.goal_type,
        target_value: payload.target_value,
        current_value: 0,
        period_start: payload.period_start,
        period_end: payload.period_end,
        is_completed: false,
        created_at: now.clone(),
        updated_at: now,
    };

    Ok((StatusCode::CREATED, Json(goal)))
}

pub async fn get_goals(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<Json<Vec<Goal>>, AppError> {
    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    let goals = db::get_goals_by_habit(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(Json(goals))
}

pub async fn get_active_goals(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<Goal>>, AppError> {
    let goals = db::get_goals_by_user(&state.pool, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(Json(goals))
}
