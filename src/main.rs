use anyhow::Result;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::sqlx_macros::migrate;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;
    let options = SqliteConnectOptions::new().foreign_keys(true).create_if_missing(true).filename(std::env::var("DATABASE_PATH")?);
    let pool = SqlitePoolOptions::new().max_connections(5).connect_with(options).await?;
    migrate!().run(&pool).await?;
    Ok(())

}
