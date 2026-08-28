mod auth;
mod db;
mod error;
mod handlers;
mod middleware;
mod models;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::net::SocketAddr;
use std::env;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use tower_http::cors::CorsLayer;
use tracing_subscriber;

use auth::JwtConfig;
use db::init_db;
use handlers::{auth as auth_handlers, goals, habits, logging, stats};

#[derive(Clone)]
struct AppState {
    pool: db::Database,
    jwt_config: JwtConfig,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load .env (if present) and environment variables
    let _ = dotenv::dotenv();

    // Initialize database
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./habit_tracker.db?mode=rwc".to_string());
    let pool = init_db(&database_url)
        .await
        .expect("Failed to initialize database");

    // Initialize JWT config
    let jwt_config = JwtConfig::new("your-secret-key-change-in-production".to_string(), 24);

    let state = AppState { pool, jwt_config };

    // Build router
    let app = Router::new()
        // Auth routes
        .route("/api/auth/register", post(auth_handlers::register))
        .route("/api/auth/login", post(auth_handlers::login))
        .route("/api/auth/profile/:user_id", get(auth_handlers::get_profile))
        
        // Habit routes
        .route("/api/users/:user_id/habits", post(habits::create_habit))
        .route("/api/users/:user_id/habits", get(habits::get_habits))
        .route(
            "/api/users/:user_id/habits/:habit_id",
            get(habits::get_habit),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id",
            put(habits::update_habit),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id/archive",
            post(habits::archive_habit),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id",
            delete(habits::delete_habit),
        )
        
        // Habit logging routes
        .route(
            "/api/users/:user_id/habits/:habit_id/logs",
            post(logging::log_habit),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id/logs",
            get(logging::get_habit_logs),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id/logs/:log_id",
            put(logging::update_log),
        )
        
        // Streak routes
        .route(
            "/api/users/:user_id/habits/:habit_id/streak",
            get(logging::get_streak),
        )
        
        // Goal routes
        .route(
            "/api/users/:user_id/habits/:habit_id/goals",
            post(goals::create_goal),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id/goals",
            get(goals::get_goals),
        )
        .route(
            "/api/users/:user_id/goals",
            get(goals::get_active_goals),
        )
        
        // Statistics routes
        .route(
            "/api/users/:user_id/statistics",
            get(stats::get_statistics),
        )
        .route(
            "/api/users/:user_id/habits/:habit_id/statistics",
            get(stats::get_habit_statistics),
        )
        
        // Health check
        .route("/health", get(health_check))
        
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
        )
        .layer(create_cors_layer())
        .with_state(state);

    // Start server (read host/port from env with sensible defaults)
    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = env::var("SERVER_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let bind_addr = format!("{}:{}", host, port);
    let addr: SocketAddr = bind_addr
        .parse()
        .expect("Failed to parse bind address from SERVER_HOST and SERVER_PORT");

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("Failed to bind to address {}: {}", addr, e);
            eprintln!("Hint: another process may be using the port. Change SERVER_PORT or stop the process.");
            std::process::exit(1);
        }
    };

    tracing::info!("Listening on http://{}", addr);

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("Server error: {}", e);
        std::process::exit(1);
    }
}

async fn health_check() -> &'static str {
    "OK"
}

fn create_cors_layer() -> CorsLayer {
    // For development, use permissive CORS
    // In production, restrict to specific origin via env var
    CorsLayer::permissive()
}
