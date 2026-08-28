use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    db,
    error::AppError,
    models::{CreateHabitRequest, Habit, UpdateHabitRequest},
    AppState,
};

pub async fn create_habit(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(payload): Json<CreateHabitRequest>,
) -> Result<(StatusCode, Json<Habit>), AppError> {
    // Validate input
    if payload.name.is_empty() {
        return Err(AppError::ValidationError("Habit name is required".to_string()));
    }

    if !["daily", "weekly", "monthly"].contains(&payload.frequency.as_str()) {
        return Err(AppError::ValidationError(
            "Frequency must be daily, weekly, or monthly".to_string(),
        ));
    }

    // Create habit
    let habit_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    db::create_habit(
        &state.pool,
        &habit_id,
        &user_id,
        &payload.name,
        payload.description.as_deref(),
        payload.category.as_deref(),
        &payload.frequency,
        payload.color.as_deref(),
    )
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Create streak tracking for this habit
    let streak_id = Uuid::new_v4().to_string();
    db::create_streak(&state.pool, &streak_id, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let habit = Habit {
        id: habit_id,
        user_id,
        name: payload.name,
        description: payload.description,
        category: payload.category,
        frequency: payload.frequency,
        color: payload.color,
        created_at: now.clone(),
        updated_at: now,
        is_active: true,
        is_archived: false,
    };

    Ok((StatusCode::CREATED, Json(habit)))
}

pub async fn get_habits(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<Habit>>, AppError> {
    let habits = db::get_habits_by_user(&state.pool, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(Json(habits))
}

pub async fn get_habit(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<Json<Habit>, AppError> {
    let habit = db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    Ok(Json(habit))
}

pub async fn update_habit(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
    Json(payload): Json<UpdateHabitRequest>,
) -> Result<Json<Habit>, AppError> {
    // Verify habit exists
    let mut habit = db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Validate frequency if provided
    if let Some(ref freq) = payload.frequency {
        if !["daily", "weekly", "monthly"].contains(&freq.as_str()) {
            return Err(AppError::ValidationError(
                "Frequency must be daily, weekly, or monthly".to_string(),
            ));
        }
    }

    // Update habit
    db::update_habit(
        &state.pool,
        &habit_id,
        &user_id,
        payload.name.as_deref(),
        payload.description.as_deref(),
        payload.category.as_deref(),
        payload.frequency.as_deref(),
        payload.color.as_deref(),
        payload.is_active,
    )
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Update local model
    if let Some(name) = payload.name {
        habit.name = name;
    }
    if let Some(desc) = payload.description {
        habit.description = Some(desc);
    }
    if let Some(cat) = payload.category {
        habit.category = Some(cat);
    }
    if let Some(freq) = payload.frequency {
        habit.frequency = freq;
    }
    if let Some(color) = payload.color {
        habit.color = Some(color);
    }
    if let Some(active) = payload.is_active {
        habit.is_active = active;
    }
    habit.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(Json(habit))
}

pub async fn archive_habit(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Archive habit
    db::archive_habit(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_habit(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    // Verify habit exists
    db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Delete habit
    db::delete_habit(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
