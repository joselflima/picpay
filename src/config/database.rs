use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use std::env;

pub async fn connect() -> Result<SqlitePool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must been set");

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
}
