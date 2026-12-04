use sqlx::{Executor, Sqlite};

use crate::models::wallet::Wallet;

pub async fn find_by_user_id<'e>(
    executor: impl Executor<'e, Database = Sqlite>,
    user_id: i64,
) -> Result<Option<Wallet>, sqlx::Error> {
    sqlx::query_as::<_, Wallet>("SELECT * FROM wallets WHERE user_id = ?")
        .bind(user_id)
        .fetch_optional(executor)
        .await
}

pub async fn set_balance<'e>(
    executor: impl Executor<'e, Database = Sqlite>,
    wallet_id: i64,
    balance: i64,
) -> Result<(), sqlx::Error> {
    let result = sqlx::query("UPDATE wallets SET balance = ? WHERE id = ?")
        .bind(balance)
        .bind(wallet_id)
        .execute(executor)
        .await?;

    if result.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(())
}
