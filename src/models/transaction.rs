use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct Transaction {
    pub id: i64,
    pub payer_wallet_id: i64,
    pub payee_wallet_id: i64,
    pub amount: i64,
    pub created_at: String,
}
