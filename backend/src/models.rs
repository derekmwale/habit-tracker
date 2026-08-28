use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Habit {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub frequency: String, // daily, weekly, monthly
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub is_active: bool,
    pub is_archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitLog {
    pub id: String,
    pub habit_id: String,
    pub user_id: String,
    pub log_date: String,
    pub status: String, // completed, skipped, missed, pending
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub habit_id: String,
    pub user_id: String,
    pub goal_type: String, // daily, weekly, monthly
    pub target_value: i32,
    pub current_value: i32,
    pub period_start: String,
    pub period_end: String,
    pub is_completed: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Streak {
    pub id: String,
    pub habit_id: String,
    pub user_id: String,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub last_completed_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

// Request/Response DTOs
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: String,
    pub username: String,
    pub email: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateHabitRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub frequency: String,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHabitRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub frequency: Option<String>,
    pub color: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateHabitLogRequest {
    pub log_date: String,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateGoalRequest {
    pub goal_type: String,
    pub target_value: i32,
    pub period_start: String,
    pub period_end: String,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct HabitWithStats {
    pub habit: Habit,
    pub streak: Streak,
    pub recent_logs: Vec<HabitLog>,
    pub completion_rate: f64,
}

#[derive(Debug, Serialize)]
pub struct StatisticsResponse {
    pub total_habits: i32,
    pub completed_today: i32,
    pub completion_rate: f64,
    pub active_streaks: Vec<StreakInfo>,
    pub weekly_activity: Vec<DailyActivity>,
}

#[derive(Debug, Serialize)]
pub struct StreakInfo {
    pub habit_name: String,
    pub current_streak: i32,
    pub longest_streak: i32,
}

#[derive(Debug, Serialize)]
pub struct DailyActivity {
    pub date: String,
    pub completed: i32,
    pub total: i32,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}
