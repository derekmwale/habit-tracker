use ormigo::OrmigoDB;
use std::error::Error;
use std::sync::Arc;

// Type alias for ormigo database wrapped in Arc for shared ownership
pub type Database = Arc<OrmigoDB>;

pub async fn init_db(database_url: &str) -> Result<Database, Box<dyn Error>> {
    // Initialize ormigo database connection (wrapping a sqlx pool)
    let db = OrmigoDB::connect(database_url).await?;

    // Run migrations - parse and execute schema
    let schema = include_str!("../schema.sql");

    // Split by semicolons and execute each statement using the underlying pool
    for statement in schema.split(';') {
        let trimmed = statement.trim();
        if !trimmed.is_empty() {
            sqlx::query(trimmed).execute(&db.pool).await?;
        }
    }

    Ok(Arc::new(db))
}

pub async fn create_user(
    db: &Database,
    id: &str,
    username: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash) VALUES (?, ?, ?, ?)"
    )
    .bind(id)
    .bind(username)
    .bind(email)
    .bind(password_hash)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn get_user_by_email(
    db: &Database,
    email: &str,
) -> Result<Option<crate::models::User>, Box<dyn Error>> {
    let user = sqlx::query_as::<_, (String, String, String, String, String, String, bool)>(
        "SELECT id, username, email, password_hash, created_at, updated_at, is_active FROM users WHERE email = ?"
    )
    .bind(email)
    .fetch_optional(&db.pool)
    .await?;

    Ok(user.map(|(id, username, email, password_hash, created_at, updated_at, is_active)| {
        crate::models::User {
            id,
            username,
            email,
            password_hash,
            created_at,
            updated_at,
            is_active,
        }
    }))
}

pub async fn get_user_by_id(
    db: &Database,
    id: &str,
) -> Result<Option<crate::models::User>, Box<dyn Error>> {
    let user = sqlx::query_as::<_, (String, String, String, String, String, String, bool)>(
        "SELECT id, username, email, password_hash, created_at, updated_at, is_active FROM users WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(&db.pool)
    .await?;

    Ok(user.map(|(id, username, email, password_hash, created_at, updated_at, is_active)| {
        crate::models::User {
            id,
            username,
            email,
            password_hash,
            created_at,
            updated_at,
            is_active,
        }
    }))
}

pub async fn create_habit(
    db: &Database,
    id: &str,
    user_id: &str,
    name: &str,
    description: Option<&str>,
    category: Option<&str>,
    frequency: &str,
    color: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "INSERT INTO habits (id, user_id, name, description, category, frequency, color) VALUES (?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(description)
    .bind(category)
    .bind(frequency)
    .bind(color)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn get_habits_by_user(
    db: &Database,
    user_id: &str,
) -> Result<Vec<crate::models::Habit>, Box<dyn Error>> {
    let habits = sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, Option<String>, String, String, bool, bool)>(
        "SELECT id, user_id, name, description, category, frequency, color, created_at, updated_at, is_active, is_archived FROM habits WHERE user_id = ? AND is_active = 1 ORDER BY created_at DESC"
    )
    .bind(user_id)
    .fetch_all(&db.pool)
    .await?;

    Ok(habits.into_iter().map(|(id, user_id, name, description, category, frequency, color, created_at, updated_at, is_active, is_archived)| {
        crate::models::Habit {
            id,
            user_id,
            name,
            description,
            category,
            frequency,
            color,
            created_at,
            updated_at,
            is_active,
            is_archived,
        }
    }).collect())
}

pub async fn get_habit_by_id(
    db: &Database,
    id: &str,
    user_id: &str,
) -> Result<Option<crate::models::Habit>, Box<dyn Error>> {
    let habit = sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>, String, Option<String>, String, String, bool, bool)>(
        "SELECT id, user_id, name, description, category, frequency, color, created_at, updated_at, is_active, is_archived FROM habits WHERE id = ? AND user_id = ?"
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(&db.pool)
    .await?;

    Ok(habit.map(|(id, user_id, name, description, category, frequency, color, created_at, updated_at, is_active, is_archived)| {
        crate::models::Habit {
            id,
            user_id,
            name,
            description,
            category,
            frequency,
            color,
            created_at,
            updated_at,
            is_active,
            is_archived,
        }
    }))
}

pub async fn update_habit(
    db: &Database,
    id: &str,
    user_id: &str,
    name: Option<&str>,
    description: Option<&str>,
    category: Option<&str>,
    frequency: Option<&str>,
    color: Option<&str>,
    is_active: Option<bool>,
) -> Result<(), Box<dyn Error>> {
    if name.is_none() && description.is_none() && category.is_none() 
        && frequency.is_none() && color.is_none() && is_active.is_none() {
        return Ok(());
    }

    // Build dynamic query based on provided fields
    if let Some(n) = name {
        sqlx::query("UPDATE habits SET name = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
            .bind(n)
            .bind(id)
            .bind(user_id)
            .execute(&db.pool)
            .await?;
    }
    if let Some(d) = description {
        sqlx::query("UPDATE habits SET description = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
            .bind(d)
            .bind(id)
            .bind(user_id)
            .execute(&db.pool)
            .await?;
    }
    if let Some(c) = category {
        sqlx::query("UPDATE habits SET category = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
            .bind(c)
            .bind(id)
            .bind(user_id)
            .execute(&db.pool)
            .await?;
    }
    if let Some(f) = frequency {
        sqlx::query("UPDATE habits SET frequency = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
            .bind(f)
            .bind(id)
            .bind(user_id)
            .execute(&db.pool)
            .await?;
    }
    if let Some(col) = color {
        sqlx::query("UPDATE habits SET color = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
            .bind(col)
            .bind(id)
            .bind(user_id)
            .execute(&db.pool)
            .await?;
    }
    if let Some(a) = is_active {
        sqlx::query("UPDATE habits SET is_active = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
            .bind(a)
            .bind(id)
            .bind(user_id)
            .execute(&db.pool)
            .await?;
    }

    Ok(())
}

pub async fn archive_habit(
    db: &Database,
    id: &str,
    user_id: &str,
) -> Result<(), Box<dyn Error>> {
    sqlx::query("UPDATE habits SET is_archived = 1, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(user_id)
        .execute(&db.pool)
        .await?;

    Ok(())
}

pub async fn delete_habit(
    db: &Database,
    id: &str,
    user_id: &str,
) -> Result<(), Box<dyn Error>> {
    sqlx::query("UPDATE habits SET is_active = 0, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?")
        .bind(id)
        .bind(user_id)
        .execute(&db.pool)
        .await?;

    Ok(())
}

pub async fn create_habit_log(
    db: &Database,
    id: &str,
    habit_id: &str,
    user_id: &str,
    log_date: &str,
    status: &str,
    notes: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "INSERT INTO habit_logs (id, habit_id, user_id, log_date, status, notes) VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind(id)
    .bind(habit_id)
    .bind(user_id)
    .bind(log_date)
    .bind(status)
    .bind(notes)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn get_habit_logs_by_habit(
    db: &Database,
    habit_id: &str,
    user_id: &str,
    days: i32,
) -> Result<Vec<crate::models::HabitLog>, Box<dyn Error>> {
    let logs = sqlx::query_as::<_, (String, String, String, String, String, Option<String>, String, String)>(
        "SELECT id, habit_id, user_id, log_date, status, notes, created_at, updated_at FROM habit_logs WHERE habit_id = ? AND user_id = ? AND log_date >= date('now', '-' || ? || ' days') ORDER BY log_date DESC"
    )
    .bind(habit_id)
    .bind(user_id)
    .bind(days)
    .fetch_all(&db.pool)
    .await?;

    Ok(logs.into_iter().map(|(id, habit_id, user_id, log_date, status, notes, created_at, updated_at)| {
        crate::models::HabitLog {
            id,
            habit_id,
            user_id,
            log_date,
            status,
            notes,
            created_at,
            updated_at,
        }
    }).collect())
}

pub async fn get_habit_log(
    db: &Database,
    habit_id: &str,
    log_date: &str,
    user_id: &str,
) -> Result<Option<crate::models::HabitLog>, Box<dyn Error>> {
    let log = sqlx::query_as::<_, (String, String, String, String, String, Option<String>, String, String)>(
        "SELECT id, habit_id, user_id, log_date, status, notes, created_at, updated_at FROM habit_logs WHERE habit_id = ? AND log_date = ? AND user_id = ?"
    )
    .bind(habit_id)
    .bind(log_date)
    .bind(user_id)
    .fetch_optional(&db.pool)
    .await?;

    Ok(log.map(|(id, habit_id, user_id, log_date, status, notes, created_at, updated_at)| {
        crate::models::HabitLog {
            id,
            habit_id,
            user_id,
            log_date,
            status,
            notes,
            created_at,
            updated_at,
        }
    }))
}

pub async fn update_habit_log(
    db: &Database,
    id: &str,
    status: &str,
    notes: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "UPDATE habit_logs SET status = ?, notes = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?"
    )
    .bind(status)
    .bind(notes)
    .bind(id)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn create_streak(
    db: &Database,
    id: &str,
    habit_id: &str,
    user_id: &str,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "INSERT INTO streaks (id, habit_id, user_id, current_streak, longest_streak) VALUES (?, ?, ?, 0, 0)"
    )
    .bind(id)
    .bind(habit_id)
    .bind(user_id)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn get_streak(
    db: &Database,
    habit_id: &str,
    user_id: &str,
) -> Result<Option<crate::models::Streak>, Box<dyn Error>> {
    let streak = sqlx::query_as::<_, (String, String, String, i32, i32, Option<String>, String, String)>(
        "SELECT id, habit_id, user_id, current_streak, longest_streak, last_completed_date, created_at, updated_at FROM streaks WHERE habit_id = ? AND user_id = ?"
    )
    .bind(habit_id)
    .bind(user_id)
    .fetch_optional(&db.pool)
    .await?;

    Ok(streak.map(|(id, habit_id, user_id, current_streak, longest_streak, last_completed_date, created_at, updated_at)| {
        crate::models::Streak {
            id,
            habit_id,
            user_id,
            current_streak,
            longest_streak,
            last_completed_date,
            created_at,
            updated_at,
        }
    }))
}

pub async fn get_streaks_by_user(
    db: &Database,
    user_id: &str,
) -> Result<Vec<crate::models::Streak>, Box<dyn Error>> {
    let streaks = sqlx::query_as::<_, (String, String, String, i32, i32, Option<String>, String, String)>(
        "SELECT id, habit_id, user_id, current_streak, longest_streak, last_completed_date, created_at, updated_at FROM streaks WHERE user_id = ?"
    )
    .bind(user_id)
    .fetch_all(&db.pool)
    .await?;

    Ok(streaks.into_iter().map(|(id, habit_id, user_id, current_streak, longest_streak, last_completed_date, created_at, updated_at)| {
        crate::models::Streak {
            id,
            habit_id,
            user_id,
            current_streak,
            longest_streak,
            last_completed_date,
            created_at,
            updated_at,
        }
    }).collect())
}

pub async fn update_streak(
    db: &Database,
    habit_id: &str,
    user_id: &str,
    current_streak: i32,
    longest_streak: i32,
    last_completed_date: &str,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "UPDATE streaks SET current_streak = ?, longest_streak = ?, last_completed_date = ?, updated_at = CURRENT_TIMESTAMP WHERE habit_id = ? AND user_id = ?"
    )
    .bind(current_streak)
    .bind(longest_streak)
    .bind(last_completed_date)
    .bind(habit_id)
    .bind(user_id)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn create_goal(
    db: &Database,
    id: &str,
    habit_id: &str,
    user_id: &str,
    goal_type: &str,
    target_value: i32,
    period_start: &str,
    period_end: &str,
) -> Result<(), Box<dyn Error>> {
    sqlx::query(
        "INSERT INTO goals (id, habit_id, user_id, goal_type, target_value, period_start, period_end) VALUES (?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(id)
    .bind(habit_id)
    .bind(user_id)
    .bind(goal_type)
    .bind(target_value)
    .bind(period_start)
    .bind(period_end)
    .execute(&db.pool)
    .await?;

    Ok(())
}

pub async fn get_goals_by_habit(
    db: &Database,
    habit_id: &str,
    user_id: &str,
) -> Result<Vec<crate::models::Goal>, Box<dyn Error>> {
    let goals = sqlx::query_as::<_, (String, String, String, String, i32, i32, String, String, bool, String, String)>(
        "SELECT id, habit_id, user_id, goal_type, target_value, current_value, period_start, period_end, is_completed, created_at, updated_at FROM goals WHERE habit_id = ? AND user_id = ?"
    )
    .bind(habit_id)
    .bind(user_id)
    .fetch_all(&db.pool)
    .await?;

    Ok(goals.into_iter().map(|(id, habit_id, user_id, goal_type, target_value, current_value, period_start, period_end, is_completed, created_at, updated_at)| {
        crate::models::Goal {
            id,
            habit_id,
            user_id,
            goal_type,
            target_value,
            current_value,
            period_start,
            period_end,
            is_completed,
            created_at,
            updated_at,
        }
    }).collect())
}

pub async fn get_goals_by_user(
    db: &Database,
    user_id: &str,
) -> Result<Vec<crate::models::Goal>, Box<dyn Error>> {
    let goals = sqlx::query_as::<_, (String, String, String, String, i32, i32, String, String, bool, String, String)>(
        "SELECT id, habit_id, user_id, goal_type, target_value, current_value, period_start, period_end, is_completed, created_at, updated_at FROM goals WHERE user_id = ? AND is_completed = 0"
    )
    .bind(user_id)
    .fetch_all(&db.pool)
    .await?;

    Ok(goals.into_iter().map(|(id, habit_id, user_id, goal_type, target_value, current_value, period_start, period_end, is_completed, created_at, updated_at)| {
        crate::models::Goal {
            id,
            habit_id,
            user_id,
            goal_type,
            target_value,
            current_value,
            period_start,
            period_end,
            is_completed,
            created_at,
            updated_at,
        }
    }).collect())
}
