-- 001_init: core ledger schema. Money is integer cents (NZD). Dates are ISO YYYY-MM-DD.

CREATE TABLE categories (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    ledger      TEXT NOT NULL CHECK (ledger IN ('personal', 'business')),
    kind        TEXT NOT NULL CHECK (kind IN ('income', 'expense')),
    ir3_code    TEXT,
    UNIQUE (name, ledger, kind)
);

CREATE TABLE transactions (
    id              INTEGER PRIMARY KEY,
    date            TEXT NOT NULL,
    description     TEXT NOT NULL,
    amount_cents    INTEGER NOT NULL,          -- signed: negative = money out, positive = money in; transfers store the positive magnitude
    type            TEXT NOT NULL CHECK (type IN ('expense', 'income', 'transfer')),
    transfer_from   TEXT CHECK (transfer_from IN ('personal', 'business')),
    transfer_to     TEXT CHECK (transfer_to IN ('personal', 'business')),
    note            TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    CHECK (type = 'transfer'  AND transfer_from IS NOT NULL AND transfer_to IS NOT NULL AND transfer_from <> transfer_to
        OR type <> 'transfer' AND transfer_from IS NULL AND transfer_to IS NULL)
);

-- One statement line can be divided across ledgers and categories.
-- For expense/income transactions the splits must sum to amount_cents (enforced in code).
-- Transfers carry no splits; they are seen via transfer_from / transfer_to.
CREATE TABLE splits (
    id              INTEGER PRIMARY KEY,
    transaction_id  INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    ledger          TEXT NOT NULL CHECK (ledger IN ('personal', 'business')),
    category_id     INTEGER REFERENCES categories(id),
    amount_cents    INTEGER NOT NULL           -- signed, same sign as the parent transaction
);

CREATE TABLE attachments (
    id              INTEGER PRIMARY KEY,
    transaction_id  INTEGER NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
    file_path       TEXT NOT NULL,             -- relative to the user-chosen attachments root
    original_name   TEXT NOT NULL,
    mime_type       TEXT,
    size_bytes      INTEGER NOT NULL,
    added_at        TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE recurring (
    id              INTEGER PRIMARY KEY,
    description     TEXT NOT NULL,
    amount_cents    INTEGER NOT NULL,          -- signed like transactions
    type            TEXT NOT NULL CHECK (type IN ('expense', 'income')),
    ledger          TEXT NOT NULL CHECK (ledger IN ('personal', 'business')),
    category_id     INTEGER REFERENCES categories(id),
    frequency       TEXT NOT NULL CHECK (frequency IN ('weekly', 'fortnightly', 'monthly', 'yearly')),
    next_due_date   TEXT NOT NULL,
    active          INTEGER NOT NULL DEFAULT 1
);

CREATE INDEX idx_splits_transaction ON splits(transaction_id);
CREATE INDEX idx_attachments_transaction ON attachments(transaction_id);
CREATE INDEX idx_transactions_date ON transactions(date);
CREATE INDEX idx_recurring_due ON recurring(active, next_due_date);
