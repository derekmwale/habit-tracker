# Habit Tracker - Project Structure

## Directory Layout

```
ormigo_app/
│
├── src/                          # Application source code
│   ├── main.rs                   # Application entry point and routing
│   │   - 144 lines
│   │   - Server setup (Axum)
│   │   - Route definitions (25+ endpoints)
│   │   - Application state management
│   │   - Error handling
│   │
│   ├── auth.rs                   # Authentication utilities
│   │   - 70 lines
│   │   - JWT token generation
│   │   - JWT token verification
│   │   - Password hashing (bcrypt)
│   │   - Password verification
│   │   - JwtConfig struct
│   │
│   ├── db.rs                     # Database operations
│   │   - 370+ lines
│   │   - Database initialization
│   │   - SQLite pool setup
│   │   - User operations (create, get)
│   │   - Habit operations (CRUD)
│   │   - Habit log operations (CRUD)
│   │   - Goal operations (CRUD)
│   │   - Streak operations (CRUD + update)
│   │   - Query optimizations
│   │
│   ├── error.rs                  # Error handling
│   │   - 50 lines
│   │   - AppError enum
│   │   - IntoResponse implementation
│   │   - Error to HTTP mapping
│   │   - Consistent error responses
│   │
│   ├── models.rs                 # Data models and DTOs
│   │   - 165 lines
│   │   - User struct
│   │   - Habit struct
│   │   - HabitLog struct
│   │   - Goal struct
│   │   - Streak struct
│   │   - Request DTOs (Register, Login, Create*)
│   │   - Response DTOs (Auth, Statistics)
│   │   - Helper types
│   │
│   ├── middleware.rs             # Authentication middleware
│   │   - 60 lines
│   │   - AuthUser extractor
│   │   - AuthError types
│   │   - JWT validation middleware
│   │   - Authorization header handling
│   │
│   └── handlers/                 # API endpoint handlers
│       ├── mod.rs                # Module exports
│       │
│       ├── auth.rs               # Authentication endpoints
│       │   - 110 lines
│       │   - POST /api/auth/register
│       │   - POST /api/auth/login
│       │   - GET /api/auth/profile/:user_id
│       │   - User creation logic
│       │   - Token generation
│       │   - Validation
│       │
│       ├── habits.rs             # Habit management endpoints
│       │   - 160 lines
│       │   - POST /api/users/:user_id/habits (create)
│       │   - GET /api/users/:user_id/habits (list)
│       │   - GET /api/users/:user_id/habits/:habit_id (get)
│       │   - PUT /api/users/:user_id/habits/:habit_id (update)
│       │   - POST /api/users/:user_id/habits/:habit_id/archive
│       │   - DELETE /api/users/:user_id/habits/:habit_id
│       │   - CRUD operations
│       │   - Validation
│       │
│       ├── logging.rs            # Habit logging endpoints
│       │   - 195 lines
│       │   - POST /api/users/:user_id/habits/:habit_id/logs (create)
│       │   - GET /api/users/:user_id/habits/:habit_id/logs (list)
│       │   - PUT /api/users/:user_id/habits/:habit_id/logs/:log_id (update)
│       │   - GET /api/users/:user_id/habits/:habit_id/streak
│       │   - Streak calculations
│       │   - Date logic
│       │   - Status validation
│       │
│       ├── goals.rs              # Goal management endpoints
│       │   - 95 lines
│       │   - POST /api/users/:user_id/habits/:habit_id/goals (create)
│       │   - GET /api/users/:user_id/habits/:habit_id/goals (list)
│       │   - GET /api/users/:user_id/goals (active goals)
│       │   - Goal creation
│       │   - Validation
│       │
│       └── stats.rs              # Statistics endpoints
│           - 150 lines
│           - GET /api/users/:user_id/statistics (dashboard)
│           - GET /api/users/:user_id/habits/:habit_id/statistics
│           - Completion rate calculation
│           - Weekly activity aggregation
│           - Streak summary
│
├── Cargo.toml                    # Project configuration
│   - Package metadata
│   - Rust edition (2021)
│   - Dependencies list
│   - Version specifications
│
├── schema.sql                    # Database schema
│   - 120 lines
│   - CREATE TABLE users
│   - CREATE TABLE habits
│   - CREATE TABLE habit_logs
│   - CREATE TABLE goals
│   - CREATE TABLE streaks
│   - Foreign keys and constraints
│   - Indexes for optimization
│
├── .env.example                  # Environment configuration template
│   - DATABASE_URL
│   - JWT_SECRET
│   - JWT_EXPIRATION_HOURS
│   - SERVER_HOST
│   - SERVER_PORT
│   - RUST_LOG
│
├── README.md                     # Complete API documentation
│   - Features overview
│   - Tech stack
│   - Getting started
│   - 25+ API endpoint documentation
│   - Request/response examples
│   - Status values
│   - Frequency options
│   - Error codes
│   - Development guide
│
├── QUICKSTART.md                 # Quick start guide
│   - Prerequisites
│   - Installation steps
│   - Running the server
│   - Testing with curl
│   - Recommended workflow
│   - Troubleshooting
│
├── IMPLEMENTATION.md             # Architecture and design guide
│   - Architecture overview
│   - Design patterns
│   - Database design
│   - Authentication flow
│   - Streak algorithm
│   - Performance optimizations
│   - Testing strategy
│   - Extensibility guide
│
├── PROJECT_SUMMARY.md            # Project overview
│   - Features summary
│   - Technology stack
│   - Project metrics
│   - API capabilities
│   - Database schema overview
│   - File guide
│
├── FEATURES.md                   # Comprehensive feature checklist
│   - Core functionality status
│   - All features listed
│   - Technical stack verification
│   - Security features
│   - Code quality metrics
│   - Completion summary
│
├── examples.sh                   # API usage examples
│   - User registration
│   - Login workflow
│   - Habit creation
│   - Logging activities
│   - Goal creation
│   - Statistics retrieval
│   - Example requests and responses
│
├── target/                       # Build artifacts (ignored in version control)
│   ├── debug/
│   │   ├── ormigo_app           # Debug binary
│   │   └── deps/                # Dependency artifacts
│   │
│   ├── release/
│   │   ├── ormigo_app           # Release binary (5.7MB)
│   │   └── deps/                # Dependency artifacts
│   │
│   └── build/                   # Build scripts output
│
├── habit_tracker.db              # SQLite database (created at runtime)
│
└── .gitignore                    # Git ignore rules
    - /target/
    - Cargo.lock
    - *.db
    - .env
```

## File Statistics

### Source Code
- **main.rs**: 144 lines - Application setup and routing
- **auth.rs**: 70 lines - JWT and password utilities
- **db.rs**: 370+ lines - Database operations
- **error.rs**: 50 lines - Error types
- **models.rs**: 165 lines - Data structures
- **middleware.rs**: 60 lines - Authentication middleware
- **handlers/auth.rs**: 110 lines - Auth endpoints
- **handlers/habits.rs**: 160 lines - Habit CRUD
- **handlers/logging.rs**: 195 lines - Habit logging
- **handlers/goals.rs**: 95 lines - Goal management
- **handlers/stats.rs**: 150 lines - Statistics

**Total Code**: ~1,500 lines of Rust

### Database
- **schema.sql**: 120 lines - 5 tables with indexes

### Documentation
- **README.md**: ~450 lines - API documentation
- **QUICKSTART.md**: ~300 lines - Setup guide
- **IMPLEMENTATION.md**: ~400 lines - Architecture guide
- **PROJECT_SUMMARY.md**: ~350 lines - Project overview
- **FEATURES.md**: ~500 lines - Feature checklist

### Configuration
- **Cargo.toml**: 45 lines - Dependencies
- **.env.example**: 10 lines - Configuration

### Utilities
- **examples.sh**: 300+ lines - API examples

**Total Documentation**: ~2,000+ lines

## Key Files by Purpose

### Getting Started
1. Start here: `QUICKSTART.md`
2. Run: `cargo run --release`
3. Test: `./examples.sh` or use `curl`

### Understanding the API
1. Reference: `README.md`
2. Examples: `examples.sh`

### Understanding the Code
1. Architecture: `IMPLEMENTATION.md`
2. Features: `FEATURES.md`
3. Source: `/src` directory

### Database
1. Schema: `schema.sql`
2. Initialization: `src/db.rs`

### Configuration
1. Template: `.env.example`
2. Copy to: `.env` (not tracked)

## Development Workflow

### First-time Setup
```
1. git clone ...
2. cd ormigo_app
3. cargo build --release
4. ./target/release/ormigo_app
```

### Daily Development
```
1. cargo run              # Start server in debug mode
2. ./examples.sh          # Test with API calls
3. cargo fmt              # Format code
4. cargo clippy           # Lint code
```

### Deployment
```
1. cargo build --release
2. Copy target/release/ormigo_app
3. Copy .env with production config
4. Run on server
```

## Module Dependencies

```
main.rs
├── auth.rs (jwt, password utilities)
├── db.rs (database operations)
├── error.rs (error types)
├── models.rs (data structures)
├── middleware.rs (auth middleware)
└── handlers/
    ├── auth.rs (depends on auth.rs, db.rs)
    ├── habits.rs (depends on db.rs)
    ├── logging.rs (depends on db.rs, datetime)
    ├── goals.rs (depends on db.rs, datetime)
    └── stats.rs (depends on db.rs, logging.rs)
```

## Cargo Dependencies Tree (Top Level)

```
axum 0.7                     - Web framework
├── tokio                    - Async runtime
├── tower                    - Middleware
└── tower-http               - HTTP utilities

sqlx 0.7                     - Type-safe SQL
└── sqlx-sqlite              - SQLite support

jsonwebtoken 9               - JWT tokens
serde 1                      - Serialization
chrono 0.4                   - Date/time
bcrypt 0.15                  - Password hashing
uuid 1                       - Unique IDs
futures 0.3                  - Async utilities
tracing 0.1                  - Logging
```

## Build Artifacts

### Debug Build
- **Size**: Variable (development)
- **Location**: `target/debug/ormigo_app`
- **Optimized**: No (fast compile)

### Release Build
- **Size**: 5.7 MB (stripped)
- **Location**: `target/release/ormigo_app`
- **Optimized**: Yes (LTOR, LTO, codegen)
- **Performance**: Optimized for production

## Database File

### Location
- **Created at runtime** if not exists
- **File**: `habit_tracker.db`
- **Size**: ~100 KB (empty) → grows with data
- **Format**: SQLite 3

## Total Project Size

- **Source Code**: ~1,500 lines
- **Documentation**: ~2,000+ lines
- **Configuration**: 55 lines
- **Database Schema**: 120 lines
- **Examples**: 300+ lines

**Total**: ~4,000 lines (including documentation)
