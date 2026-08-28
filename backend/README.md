# Habit Tracker - Production-Ready Rust Backend

A full-stack habit tracking application built with Rust, Axum, SQLx, and SQLite. This project showcases modern Rust backend development with production-grade architecture, async/await patterns, and comprehensive API design.

## Features

### Core Functionality
- **User Authentication**: JWT-based authentication with secure password hashing
- **Habit Management**: Create, update, archive, and delete habits with categories and custom colors
- **Daily Logging**: Log habit completion with multiple status options (completed, skipped, missed, pending)
- **Streak Tracking**: Automatic streak calculation with current and longest streak tracking
- **Goal Setting**: Create goals for habits with daily, weekly, and monthly targets
- **Statistics Dashboard**: Comprehensive analytics including completion rates and activity trends

### Technology Stack
- **Web Framework**: Axum (high-performance async web framework)
- **Database**: SQLite with SQLx for type-safe queries
- **Authentication**: JWT tokens with bcrypt password hashing
- **Date/Time**: Chrono for date calculations and formatting
- **Async Runtime**: Tokio
- **Error Handling**: Comprehensive error types and middleware

## Project Structure

```
src/
├── main.rs           # Application setup and routing
├── auth.rs          # JWT and password hashing utilities
├── db.rs            # Database operations and queries
├── error.rs         # Error types and responses
├── models.rs        # Data models and DTOs
├── middleware.rs    # Authentication middleware
└── handlers/
    ├── auth.rs      # Authentication endpoints
    ├── habits.rs    # Habit CRUD endpoints
    ├── logging.rs   # Habit logging and streak endpoints
    ├── goals.rs     # Goal management endpoints
    ├── stats.rs     # Statistics and analytics endpoints
    └── mod.rs       # Module exports
```

## Database Schema

### Tables
- **users**: User accounts with hashed passwords
- **habits**: User's habit definitions with metadata
- **habit_logs**: Daily entries for habit tracking
- **goals**: User-defined goals for habits
- **streaks**: Streak tracking data (current and longest)

## Getting Started

### Prerequisites
- Rust 1.70+
- Cargo

### Installation

```bash
# Clone the repository
cd ormigo_app

# Build the project
cargo build --release

# Run the application
cargo run --release
```

The server will start on `http://127.0.0.1:3000`

## API Documentation

### Authentication Endpoints

#### Register User
```bash
POST /api/auth/register

Content-Type: application/json
{
  "username": "john_doe",
  "email": "john@example.com",
  "password": "securepassword123"
}

Response: 201 Created
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
  "user": {
    "id": "uuid",
    "username": "john_doe",
    "email": "john@example.com",
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

#### Login
```bash
POST /api/auth/login

Content-Type: application/json
{
  "email": "john@example.com",
  "password": "securepassword123"
}

Response: 200 OK
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
  "user": {
    "id": "uuid",
    "username": "john_doe",
    "email": "john@example.com",
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

#### Get Profile
```bash
GET /api/auth/profile/:user_id

Response: 200 OK
{
  "id": "uuid",
  "username": "john_doe",
  "email": "john@example.com",
  "created_at": "2024-01-15T10:30:00Z"
}
```

### Habit Endpoints

#### Create Habit
```bash
POST /api/users/:user_id/habits

Content-Type: application/json
{
  "name": "Morning Exercise",
  "description": "30 minutes of cardio",
  "category": "health",
  "frequency": "daily",
  "color": "#FF5733"
}

Response: 201 Created
{
  "id": "uuid",
  "user_id": "user-uuid",
  "name": "Morning Exercise",
  "description": "30 minutes of cardio",
  "category": "health",
  "frequency": "daily",
  "color": "#FF5733",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  "is_active": true,
  "is_archived": false
}
```

#### Get All Habits
```bash
GET /api/users/:user_id/habits

Response: 200 OK
[
  {
    "id": "uuid",
    "user_id": "user-uuid",
    "name": "Morning Exercise",
    ...
  }
]
```

#### Get Single Habit
```bash
GET /api/users/:user_id/habits/:habit_id

Response: 200 OK
{
  "id": "uuid",
  "user_id": "user-uuid",
  "name": "Morning Exercise",
  ...
}
```

#### Update Habit
```bash
PUT /api/users/:user_id/habits/:habit_id

Content-Type: application/json
{
  "name": "Updated Exercise",
  "frequency": "weekly"
}

Response: 200 OK
{
  "id": "uuid",
  ...
}
```

#### Archive Habit
```bash
POST /api/users/:user_id/habits/:habit_id/archive

Response: 204 No Content
```

#### Delete Habit
```bash
DELETE /api/users/:user_id/habits/:habit_id

Response: 204 No Content
```

### Habit Logging Endpoints

#### Log Habit Activity
```bash
POST /api/users/:user_id/habits/:habit_id/logs

Content-Type: application/json
{
  "log_date": "2024-01-15",
  "status": "completed",
  "notes": "Felt great today"
}

Response: 201 Created
{
  "id": "uuid",
  "habit_id": "habit-uuid",
  "user_id": "user-uuid",
  "log_date": "2024-01-15",
  "status": "completed",
  "notes": "Felt great today",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z"
}
```

#### Get Habit Logs (Last 30 Days)
```bash
GET /api/users/:user_id/habits/:habit_id/logs

Response: 200 OK
[
  {
    "id": "uuid",
    "habit_id": "habit-uuid",
    "log_date": "2024-01-15",
    "status": "completed",
    ...
  }
]
```

#### Update Habit Log
```bash
PUT /api/users/:user_id/habits/:habit_id/logs/:log_id

Content-Type: application/json
{
  "log_date": "2024-01-15",
  "status": "skipped",
  "notes": "Too busy"
}

Response: 200 OK
{
  ...
}
```

#### Get Habit Streak
```bash
GET /api/users/:user_id/habits/:habit_id/streak

Response: 200 OK
{
  "id": "uuid",
  "habit_id": "habit-uuid",
  "user_id": "user-uuid",
  "current_streak": 5,
  "longest_streak": 12,
  "last_completed_date": "2024-01-15",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z"
}
```

### Goal Endpoints

#### Create Goal
```bash
POST /api/users/:user_id/habits/:habit_id/goals

Content-Type: application/json
{
  "goal_type": "daily",
  "target_value": 5,
  "period_start": "2024-01-15",
  "period_end": "2024-01-31"
}

Response: 201 Created
{
  "id": "uuid",
  "habit_id": "habit-uuid",
  "user_id": "user-uuid",
  "goal_type": "daily",
  "target_value": 5,
  "current_value": 0,
  "period_start": "2024-01-15",
  "period_end": "2024-01-31",
  "is_completed": false,
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z"
}
```

#### Get Habit Goals
```bash
GET /api/users/:user_id/habits/:habit_id/goals

Response: 200 OK
[
  {
    "id": "uuid",
    ...
  }
]
```

#### Get Active User Goals
```bash
GET /api/users/:user_id/goals

Response: 200 OK
[
  {
    "id": "uuid",
    ...
  }
]
```

### Statistics Endpoints

#### Get User Dashboard Statistics
```bash
GET /api/users/:user_id/statistics

Response: 200 OK
{
  "total_habits": 5,
  "completed_today": 3,
  "completion_rate": 72.5,
  "active_streaks": [
    {
      "habit_name": "Morning Exercise",
      "current_streak": 5,
      "longest_streak": 12
    }
  ],
  "weekly_activity": [
    {
      "date": "2024-01-15",
      "completed": 4,
      "total": 5
    }
  ]
}
```

#### Get Habit Statistics
```bash
GET /api/users/:user_id/habits/:habit_id/statistics

Response: 200 OK
{
  "habit_id": "uuid",
  "habit_name": "Morning Exercise",
  "total_logs": 30,
  "completed": 25,
  "missed": 3,
  "skipped": 2,
  "completion_rate": 83.33,
  "current_streak": 5,
  "longest_streak": 12,
  "last_completed": "2024-01-15"
}
```

### Health Check
```bash
GET /health

Response: 200 OK
"OK"
```

## Status Values

- `completed`: Habit was successfully completed
- `skipped`: Habit was intentionally skipped
- `missed`: Habit was not completed and not intentionally skipped
- `pending`: Default status, not yet tracked

## Frequency Options

- `daily`: Habit repeated every day
- `weekly`: Habit repeated weekly
- `monthly`: Habit repeated monthly

## Streak Calculation

Streaks are automatically calculated when a habit is logged as "completed":

1. **Continuation**: If the last completion was yesterday, the streak increases by 1
2. **Reset**: If there's a gap in completions, the streak resets to 1
3. **Longest Streak**: Automatically updated if current streak exceeds it

## Error Responses

All errors follow a consistent JSON format:

```json
{
  "error": "400 Bad Request",
  "message": "Invalid input. Password must be at least 6 characters."
}
```

Common error codes:
- `400 Bad Request`: Validation error
- `401 Unauthorized`: Authentication error
- `404 Not Found`: Resource not found
- `409 Conflict`: Resource already exists
- `500 Internal Server Error`: Server error

## Development

### Running Tests
```bash
cargo test
```

### Building Release Binary
```bash
cargo build --release
```

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

## Performance Considerations

- SQLite with connection pooling (max 5 connections)
- Indexed queries for common lookups (user_id, habit_id, log_date)
- Efficient streak calculations using database queries
- Request/response logging with tracing

## Security

- Passwords are hashed with bcrypt (12 rounds)
- JWT tokens expire after 24 hours (configurable)
- All user data is scoped to authenticated users
- Input validation on all endpoints
- SQL injection protection via SQLx parameterized queries

## Future Enhancements

- [ ] WebSocket support for real-time updates
- [ ] Push notifications for reminders
- [ ] Habit recommendations based on user data
- [ ] Social features (sharing, challenges)
- [ ] Mobile app with offline support
- [ ] Advanced analytics and insights
- [ ] Habit templates library
- [ ] Integration with calendar systems

## License

MIT

## Contributing

Pull requests are welcome. For major changes, please open an issue first to discuss what you would like to change.

## Support

For issues or questions, please open a GitHub issue.
