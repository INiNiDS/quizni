pub mod models;

use std::sync::Arc;
use anyhow::Result;
use axum::Router;
use sqlx::{Pool, Sqlite};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::sqlx_macros::migrate;

struct State {
    pool: Pool<Sqlite>
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;
    let options = SqliteConnectOptions::new().foreign_keys(true).create_if_missing(true).filename(std::env::var("DATABASE_PATH")?);
    let pool = SqlitePoolOptions::new().max_connections(5).connect_with(options).await?;
    migrate!().run(&pool).await?;

    let state = State {pool};
    let router = Router::new()
        .route("/something", axum::routing::get(something))
        .with_state(Arc::from(state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:6769").await?; // 0.0.0.0 for server
    axum::serve(listener, router).await?;
    Ok(())

}

async fn something() -> &'static str {
    "something"
}