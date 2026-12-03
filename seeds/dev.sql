BEGIN TRANSACTION;

INSERT INTO users (
    id, full_name, document, email, password_hash, user_type
) VALUES
    (1, 'John Doe', '11111111111', 'john@example.com', 'dev-only', 0),
    (2, 'Jane Store', '22222222222222', 'jane@example.com', 'dev-only', 1);

INSERT INTO wallets (user_id, balance)
VALUES
    (1, 100000),
    (2, 50000);

COMMIT;
