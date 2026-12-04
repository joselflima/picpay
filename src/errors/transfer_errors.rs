use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransferError {
    #[error("Payer not found")]
    PayerNotFound,

    #[error("Payee not found")]
    PayeeNotFound,

    #[error("Wallet not found")]
    WalletNotFound,

    #[error("Merchant cannot send money")]
    MerchantCannotSend,

    #[error("Insufficient balance")]
    InsufficientBalance,

    #[error("Invalid transfer amount")]
    InvalidAmount,

    #[error("Cannot transfer money to yourself")]
    SelfTransfer,

    #[error("Balance limit exceeded")]
    BalanceOverflow,

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}
