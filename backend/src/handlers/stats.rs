use axum::{extract::State, Json, extract::Path};
use chrono::Utc;

use crate::{
    db,
    error::AppError,
    models::{DailyActivity, StatisticsResponse, StreakInfo},
    AppState,
};

pub async fn get_statistics(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<StatisticsResponse>, AppError> {
    // Get all habits for user
    let habits = db::get_habits_by_user(&state.pool, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let total_habits = habits.len() as i32;

    // Get today's completion
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let mut completed_today = 0;

    for habit in &habits {
        if let Ok(Some(log)) = db::get_habit_log(&state.pool, &habit.id, &today, &user_id).await {
            if log.status == "completed" {
                completed_today += 1;
            }
        }
    }

    // Get all active streaks
    let streaks = db::get_streaks_by_user(&state.pool, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let active_streaks = futures::future::try_join_all(
        streaks
            .iter()
            .filter(|s| s.current_streak > 0)
            .map(|streak| async {
                if let Ok(Some(habit)) = db::get_habit_by_id(&state.pool, &streak.habit_id, &user_id).await {
                    Ok(StreakInfo {
                        habit_name: habit.name,
                        current_streak: streak.current_streak,
                        longest_streak: streak.longest_streak,
                    })
                } else {
                    Err(AppError::HabitNotFound)
                }
            }),
    )
    .await?;

    // Calculate overall completion rate (last 30 days)
    let mut total_completed = 0;
    let mut total_entries = 0;

    for habit in &habits {
        let logs = db::get_habit_logs_by_habit(&state.pool, &habit.id, &user_id, 30)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        total_entries += logs.len();
        total_completed += logs.iter().filter(|l| l.status == "completed").count();
    }

    let completion_rate = if total_entries > 0 {
        (total_completed as f64 / total_entries as f64) * 100.0
    } else {
        0.0
    };

    // Calculate weekly activity
    let weekly_activity = calculate_weekly_activity(&state.pool, &user_id, &habits).await?;

    Ok(Json(StatisticsResponse {
        total_habits,
        completed_today,
        completion_rate,
        active_streaks,
        weekly_activity,
    }))
}

async fn calculate_weekly_activity(
    db_pool: &crate::db::Database,
    user_id: &str,
    habits: &[crate::models::Habit],
) -> Result<Vec<DailyActivity>, AppError> {
    let mut daily_activities: Vec<DailyActivity> = vec![];

    for day_offset in (0..7).rev() {
        let date = Utc::now()
            .checked_sub_signed(chrono::Duration::days(day_offset))
            .unwrap()
            .format("%Y-%m-%d")
            .to_string();

        let mut completed = 0;
        let mut total = 0;

        for habit in habits {
            if let Ok(Some(log)) = db::get_habit_log(db_pool, &habit.id, &date, user_id).await {
                total += 1;
                if log.status == "completed" {
                    completed += 1;
                }
            }
        }

        if total > 0 {
            daily_activities.push(DailyActivity {
                date,
                completed,
                total,
            });
        }
    }

    Ok(daily_activities)
}

pub async fn get_habit_statistics(
    State(state): State<AppState>,
    Path((user_id, habit_id)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Verify habit exists
    let habit = db::get_habit_by_id(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::HabitNotFound)?;

    // Get logs
    let logs = db::get_habit_logs_by_habit(&state.pool, &habit_id, &user_id, 30)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Get streak
    let streak = db::get_streak(&state.pool, &habit_id, &user_id)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or(AppError::StreakNotFound)?;

    let completed = logs.iter().filter(|l| l.status == "completed").count() as i32;
    let missed = logs.iter().filter(|l| l.status == "missed").count() as i32;
    let skipped = logs.iter().filter(|l| l.status == "skipped").count() as i32;

    let stats = serde_json::json!({
        "habit_id": habit_id,
        "habit_name": habit.name,
        "total_logs": logs.len(),
        "completed": completed,
        "missed": missed,
        "skipped": skipped,
        "completion_rate": if logs.is_empty() { 0.0 } else { (completed as f64 / logs.len() as f64) * 100.0 },
        "current_streak": streak.current_streak,
        "longest_streak": streak.longest_streak,
        "last_completed": streak.last_completed_date,
    });

    Ok(Json(stats))
}
