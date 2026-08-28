# Habit Tracker - Implementation Guide

This document provides a detailed walkthrough of the Habit Tracker architecture and key implementation decisions.

## Architecture Overview

### Layered Architecture

The application follows a clean layered architecture:

```
┌─────────────────────────────────────┐
│         HTTP Layer (main.rs)        │
│      Router & Request Handling      │
└────────────────┬────────────────────┘
                 │
┌────────────────▼────────────────────┐
│       Handler Layer (handlers/)      │
│  Request Validation & Response      │
└────────────────┬────────────────────┘
                 │
┌────────────────▼────────────────────┐
│      Business Logic Layer (auth.rs) │
│   Authentication & Authorization   │
└────────────────┬────────────────────┘
                 │
┌────────────────▼────────────────────┐
│    Database Layer (db.rs)           │
│    SQLx Queries & Transactions     │
└────────────────┬────────────────────┘
                 │
         ┌───────▼────────┐
         │   SQLite DB    │
         └────────────────┘
```

## Key Design Patterns

### 1. Error Handling (error.rs)

**Pattern**: Custom Result Types with IntoResponse

```rust
pub enum AppError {
    UserNotFound,
    InvalidCredentials,
    DatabaseError(String),
    // ... other variants
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Converts to HTTP response
    }
}
```

**Benefits**:
- Type-safe error handling
- Automatic HTTP response conversion
- Centralized error logic
- Consistent error responses to clients

### 2. State Management (main.rs)

**Pattern**: Composite Application State

```rust
#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
    jwt_config: JwtConfig,
}
```

**Benefits**:
- Single source of truth for all shared state
- Easy to extend with additional services
- Passed through all handlers via dependency injection
- Must be Clone for Axum's state system

### 3. Async/Await

All database operations and HTTP handlers are async:

```rust
pub async fn create_habit(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(payload): Json<CreateHabitRequest>,
) -> Result<(StatusCode, Json<Habit>), AppError>
```

**Benefits**:
- Non-blocking I/O
- High concurrency
- Efficient resource usage
- Tokio runtime integration

## Database Design

### Schema Highlights

#### Foreign Keys & Cascade Delete
```sql
CREATE TABLE habits (
    user_id TEXT NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);
```
Ensures data integrity when users are deleted.

#### Indexes for Performance
```sql
CREATE INDEX idx_habits_user_id ON habits(user_id);
CREATE INDEX idx_habit_logs_log_date ON habit_logs(log_date);
```
Optimizes common query patterns (user lookups, date ranges).

#### Unique Constraints
```sql
CREATE TABLE habit_logs (
    UNIQUE(habit_id, log_date),
);
```
Prevents duplicate log entries for the same date.

## Authentication Flow

### JWT Token Lifecycle

1. **Registration/Login**:
   - User provides credentials
   - Password verified with bcrypt
   - JWT token generated with expiration

2. **Token Structure**:
   ```rust
   pub struct Claims {
       pub sub: String,        // User email
       pub exp: i64,          // Expiration timestamp
       pub iat: i64,          // Issued at timestamp
       pub user_id: String,   // User ID
   }
   ```

3. **Token Usage**:
   - Client includes in Authorization header: `Bearer <token>`
   - Server validates signature and expiration
   - User ID extracted from token for operations

### Security Measures

- **Password Hashing**: Bcrypt with 12 rounds
- **Token Signing**: HMAC with secret key
- **Expiration**: 24 hours (configurable)
- **Scope**: All operations scoped to authenticated user

## Streak Calculation Algorithm

### Logic

```
When habit logged as "completed":

if no_previous_completion:
    current_streak = 1
else if last_completed == yesterday:
    current_streak += 1
else if last_completed == today:
    current_streak = current_streak (no change)
else:
    current_streak = 1 (gap detected)

if current_streak > longest_streak:
    longest_streak = current_streak
```

### Implementation

See `handlers/logging.rs::update_streak_on_completion`

## API Response Patterns

### Success Response
```json
{
  "id": "uuid",
  "user_id": "uuid",
  "name": "Morning Exercise",
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-15T10:30:00Z",
  ...
}
```

### Error Response
```json
{
  "error": "400 Bad Request",
  "message": "Habit name is required"
}
```

### Collection Response
```json
[
  { "id": "uuid1", ... },
  { "id": "uuid2", ... }
]
```

## Performance Optimizations

### 1. Connection Pooling
```rust
let pool = SqlitePoolOptions::new()
    .max_connections(5)
    .connect(database_url)
    .await?;
```

### 2. Query Optimization
- Indexes on frequently queried columns
- Parametrized queries (SQLx) prevent N+1 problems
- Limited result sets (30-day logs query)

### 3. Async Runtime
- Tokio handles concurrent requests
- Non-blocking I/O for all database operations
- Efficient memory usage for high concurrency

## Testing Strategy

### Unit Testing
Test individual functions in isolation:
```rust
#[test]
fn test_password_hashing() {
    let password = "test123";
    let hash = hash_password(password).unwrap();
    assert!(verify_password(password, &hash).unwrap());
}
```

### Integration Testing
Test complete workflows:
- Register user → Login → Create habit → Log entry → Get statistics

## Data Validation

### Input Validation

Implemented at handler layer before database operations:

```rust
// Check required fields
if payload.name.is_empty() {
    return Err(AppError::ValidationError(
        "Habit name is required".to_string()
    ));
}

// Check allowed values
if !["daily", "weekly", "monthly"].contains(&payload.frequency.as_str()) {
    return Err(AppError::ValidationError(
        "Invalid frequency".to_string()
    ));
}

// Check numeric constraints
if payload.target_value <= 0 {
    return Err(AppError::ValidationError(
        "Target must be positive".to_string()
    ));
}
```

## Extensibility Considerations

### Adding New Features

1. **Add Database Table**:
   - Update `schema.sql`
   - Create migration script

2. **Add Model**:
   - Define struct in `models.rs`
   - Add request/response DTOs

3. **Add Database Operations**:
   - Implement in `db.rs`
   - Use SQLx for type safety

4. **Add Handler**:
   - Create in `handlers/` subdirectory
   - Implement business logic

5. **Add Routes**:
   - Register in `main.rs` router
   - Integrate with existing state

### Example: Adding Reminders Feature

```rust
// 1. models.rs - Add model
pub struct Reminder {
    pub id: String,
    pub habit_id: String,
    pub time: String,
    pub enabled: bool,
    // ...
}

// 2. schema.sql - Add table
CREATE TABLE reminders (
    id TEXT PRIMARY KEY,
    habit_id TEXT NOT NULL,
    time TEXT NOT NULL,
    enabled BOOLEAN DEFAULT 1,
    FOREIGN KEY (habit_id) REFERENCES habits(id)
);

// 3. db.rs - Add database functions
pub async fn create_reminder(...) { ... }
pub async fn get_reminders_by_habit(...) { ... }

// 4. handlers/reminders.rs - Add handlers
pub async fn set_reminder(...) { ... }
pub async fn get_reminders(...) { ... }

// 5. main.rs - Add routes
.route("/api/users/:user_id/habits/:habit_id/reminders", post(...))
```

## Monitoring & Logging

### Tracing Integration

```rust
tracing::info!("Listening on http://{}", addr);
tracing::error!("Database error: {}", msg);
```

### Enable Logging

```bash
RUST_LOG=info cargo run
RUST_LOG=debug cargo run  # More verbose
```

## Deployment Considerations

### Production Checklist

- [ ] Change JWT secret to strong random value
- [ ] Use persistent SQLite or migrate to PostgreSQL
- [ ] Enable HTTPS/TLS
- [ ] Implement rate limiting
- [ ] Add request logging middleware
- [ ] Set up monitoring and alerting
- [ ] Configure database backups
- [ ] Use environment variables for all secrets
- [ ] Enable CORS as needed
- [ ] Add API versioning (/api/v1/)

## Common Patterns & Practices

### 1. Error Propagation
```rust
// Using ? operator for Result types
let user = db::get_user_by_id(&state.pool, &user_id)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?
    .ok_or(AppError::UserNotFound)?;
```

### 2. Option Handling
```rust
// Gracefully handle optional values
if let Some(description) = payload.description {
    habit.description = Some(description);
}
```

### 3. Async Iteration
```rust
// Join multiple async operations
let results = futures::future::try_join_all(
    items.iter().map(|item| async { ... })
).await?;
```

## References

- [Axum Documentation](https://docs.rs/axum/latest/axum/)
- [SQLx Documentation](https://docs.rs/sqlx/latest/sqlx/)
- [Tokio Documentation](https://tokio.rs/)
- [JWT (jsonwebtoken) Crate](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/)
- [Bcrypt Documentation](https://docs.rs/bcrypt/latest/bcrypt/)
