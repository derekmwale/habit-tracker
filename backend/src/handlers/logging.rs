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
    models::{CreateHabitLogRequest, HabitLog, Streak},
    AppState,
};

pub async fn log_habit(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
    Json(payload): Json<CreateHabitLogRequest>,
) -> Result<(StatusCode, Json<HabitLog>), AppError> {
    // Validate input
    if !["completed", "skipped", "missed", "pending"].contains(&payload.status.as_str()) {
        return Err(AppError::ValidationError(
            "Status must be completed, skipped, missed, or pending".to_string(),
        ));
    }

    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Check if log already exists for this date
    if let Ok(Some(_)) = db::get_habit_log(&state.pool, &habit_id, &payload.log_date, &user_id).await {
        return Err(AppError::ValidationError(
            "A log entry already exists for this date".to_string(),
        ));
    }

    // Create log
    let log_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    db::create_habit_log(
        &state.pool,
        &log_id,
        &habit_id,
        &user_id,
        &payload.log_date,
        &payload.status,
        payload.notes.as_deref(),
    )
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Update streak if completed
    if payload.status == "completed" {
        update_streak_on_completion(&state.pool, &habit_id, &user_id, &payload.log_date).await?;
    }

    let log = HabitLog {
        id: log_id,
        habit_id,
        user_id,
        log_date: payload.log_date,
        status: payload.status,
        notes: payload.notes,
        created_at: now.clone(),
        updated_at: now,
    };

    Ok((StatusCode::CREATED, Json(log)))
}

pub async fn update_log(
    State(state): State<AppState>,
    Path((user_id, habit_id, log_id)): Path<(String, String, String)>,
    Json(payload): Json<CreateHabitLogRequest>,
) -> Result<Json<HabitLog>, AppError> {
    // Verify habit exists
    let _habit = db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Get existing log
    let existing_log = db::get_habit_log(&state.pool, &habit_id, &payload.log_date, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitLogNotFound)?;

    // Update log
    db::update_habit_log(&state.pool, &log_id, &payload.status, payload.notes.as_deref())
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Update streak if status changed to completed
    if payload.status == "completed" && existing_log.status != "completed" {
        update_streak_on_completion(&state.pool, &habit_id, &user_id, &payload.log_date).await?;
    }

    let now = chrono::Utc::now().to_rfc3339();
    let log = HabitLog {
        id: existing_log.id,
        habit_id,
        user_id,
        log_date: payload.log_date,
        status: payload.status,
        notes: payload.notes,
        created_at: existing_log.created_at,
        updated_at: now,
    };

    Ok(Json(log))
}

pub async fn get_habit_logs(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<Json<Vec<HabitLog>>, AppError> {
    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Get last 30 days of logs
    let logs = db::get_habit_logs_by_habit(&state.pool, &habit_id, &user_id, 30)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(Json(logs))
}

pub async fn get_streak(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<Json<Streak>, AppError> {
    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Get streak
    let streak = db::get_streak(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::StreakNotFound)?;

    Ok(Json(streak))
}

async fn update_streak_on_completion(
    db_pool: &crate::db::Database,
    habit_id: &str,
    user_id: &str,
    log_date: &str,
) -> Result<(), AppError> {
    // Get current streak
    let mut streak = db::get_streak(db_pool, habit_id, user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::StreakNotFound)?;

    // Parse dates
    let today = NaiveDate::parse_from_str(log_date, "%Y-%m-%d")
        .map_err(|_| AppError::ValidationError("Invalid date format".to_string()))?;

    let yesterday = today.pred_opt().ok_or(AppError::InternalError(
        "Date calculation error".to_string(),
    ))?;

    // Check if last completed date exists
    if let Some(last_completed) = &streak.last_completed_date {
        let last_date = NaiveDate::parse_from_str(last_completed, "%Y-%m-%d")
            .map_err(|_| AppError::ValidationError("Invalid date format".to_string()))?;

        // If completed yesterday or today, increment streak
        if last_date == yesterday {
            streak.current_streak += 1;
        } else if last_date != today {
            // If there's a gap, reset streak to 1
            streak.current_streak = 1;
        }
    } else {
        // First completion
        streak.current_streak = 1;
    }

    // Update longest streak if needed
    if streak.current_streak > streak.longest_streak {
        streak.longest_streak = streak.current_streak;
    }

    // Update in database
    db::update_streak(
        db_pool,
        habit_id,
        user_id,
        streak.current_streak,
        streak.longest_streak,
        log_date,
    )
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}

#[allow(dead_code)]
pub async fn calculate_completion_rate(
    db_pool: &crate::db::Database,
    habit_id: &str,
    user_id: &str,
    days: i32,
) -> Result<f64, AppError> {
    let logs = db::get_habit_logs_by_habit(db_pool, habit_id, user_id, days)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    if logs.is_empty() {
        return Ok(0.0);
    }

    let completed = logs
        .iter()
        .filter(|l| l.status == "completed")
        .count() as f64;
    let total = logs.len() as f64;

    Ok((completed / total) * 100.0)
}
