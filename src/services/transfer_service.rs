use sqlx::SqlitePool;

use crate::{
    errors::transfer_errors::TransferError,
    repositories::{transaction_repository, user_repository, wallet_repository},
};

pub async fn transfer(
    pool: &SqlitePool,
    payer_id: i64,
    payee_id: i64,
    amount: i64,
) -> Result<i64, TransferError> {
    if amount <= 0 {
        return Err(TransferError::InvalidAmount);
    }

    if payer_id == payee_id {
        return Err(TransferError::SelfTransfer);
    }

    let mut tx = pool.begin_with("BEGIN TRANSACTION").await?;

    let payer = user_repository::find_by_id(&mut *tx, payer_id)
        .await?
        .ok_or(TransferError::PayerNotFound)?;

    user_repository::find_by_id(&mut *tx, payee_id)
        .await?
        .ok_or(TransferError::PayeeNotFound)?;

    if !payer.can_send() {
        return Err(TransferError::MerchantCannotSend);
    }

    let payer_wallet = wallet_repository::find_by_user_id(&mut *tx, payer_id)
        .await?
        .ok_or(TransferError::WalletNotFound)?;

    let payee_wallet = wallet_repository::find_by_user_id(&mut *tx, payee_id)
        .await?
        .ok_or(TransferError::WalletNotFound)?;

    if !payer_wallet.has_balance(amount) {
        return Err(TransferError::InsufficientBalance);
    }

    let payer_balance = payer_wallet.balance - amount;
    let payee_balance = payee_wallet
        .balance
        .checked_add(amount)
        .ok_or(TransferError::BalanceOverflow)?;

    wallet_repository::set_balance(&mut *tx, payer_wallet.id, payer_balance).await?;
    wallet_repository::set_balance(&mut *tx, payee_wallet.id, payee_balance).await?;

    let transaction_id =
        transaction_repository::create(&mut *tx, payer_wallet.id, payee_wallet.id, amount).await?;

    tx.commit().await?;

    Ok(transaction_id)
}
