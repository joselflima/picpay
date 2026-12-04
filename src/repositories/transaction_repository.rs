use sqlx::{Executor, Sqlite};

pub async fn create<'e>(
    executor: impl Executor<'e, Database = Sqlite>,
    payer_wallet_id: i64,
    payee_wallet_id: i64,
    amount: i64,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO transactions (
            payer_wallet_id,
            payee_wallet_id,
            amount
        ) VALUES (?, ?, ?)",
    )
    .bind(payer_wallet_id)
    .bind(payee_wallet_id)
    .bind(amount)
    .execute(executor)
    .await?;

    Ok(result.last_insert_rowid())
}
