pub mod models;

use anyhow::Result;
use axum::extract::State;
use axum::http::StatusCode;
use axum::{Json, Router};
use models::Quiz;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::sqlx_macros::migrate;
use sqlx::{Pool, Sqlite};
use std::sync::Arc;
use crate::models::{CreateUser, User};

struct AppState {
    pool: Pool<Sqlite>
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;
    let options = SqliteConnectOptions::new().foreign_keys(true).create_if_missing(true).filename(std::env::var("DATABASE_PATH")?);
    let pool = SqlitePoolOptions::new().max_connections(5).connect_with(options).await?;
    migrate!().run(&pool).await?;

    let state = AppState {pool};
    let router = Router::new()
        .route("/quizzes", axum::routing::get(get_quizzes))
        .route("/create_user", axum::routing::post(create_user))
        .with_state(Arc::from(state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:6769").await?; // 0.0.0.0 for server
    axum::serve(listener, router).await?;
    Ok(())

}

async fn get_quizzes(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Quiz>>, StatusCode> {
    let quizzes = sqlx::query_as("SELECT * FROM quizs").fetch_all(&state.pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(quizzes))
}

async fn create_user(State(state): State<Arc<AppState>>, Json(payload): Json<CreateUser>) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as("INSERT INTO users (username, clerk_id) VALUES  (?, ?) RETURNING *").bind(payload.username).bind(payload.clerk_id).fetch_one(&state.pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(user))
}