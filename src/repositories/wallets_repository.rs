use sqlx::SqlitePool;

use crate::models::wallet::Wallet;

pub async fn find_by_id(pool: &SqlitePool, user_id: i64) -> Result<Option<Wallet>, sqlx::Error> {
    sqlx::query_as::<_, Wallet>("SELECT * FROM wallets WHERE user_id = ?")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}
