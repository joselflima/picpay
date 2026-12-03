use sqlx::FromRow;

#[derive(FromRow, Debug)]
pub struct Wallet {
    pub id: i64,
    pub user_id: i64,
    pub balance: i64,
}

impl Wallet {
    pub fn has_balance(&self, amount: i64) -> bool {
        self.balance >= amount && amount > 0
    }
}
