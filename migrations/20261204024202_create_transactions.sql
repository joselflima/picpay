-- Add migration script here
CREATE TABLE transactions (
    id INTEGER PRIMARY KEY,
    payer_wallet_id INTEGER NOT NULL,
    payee_wallet_id INTEGER NOT NULL,
    amount INTEGER NOT NULL CHECK (amount > 0),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (payer_wallet_id) REFERENCES wallets(id),
    FOREIGN KEY (payee_wallet_id) REFERENCES wallets(id),

    CHECK (payer_wallet_id != payee_wallet_id)
);
