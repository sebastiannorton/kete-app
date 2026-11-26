use std::fmt;

#[derive(Debug)]
pub enum LedgerError {
    Db(rusqlite::Error),
    Io(std::io::Error),
    EmptySplits,
    SplitsDoNotSum {
        amount_cents: i64,
        sum_cents: i64,
    },
    SplitSignMismatch {
        split_amount_cents: i64,
        transaction_amount_cents: i64,
    },
    InvalidTransfer(String),
    CategoryNotFound(i64),
    CategoryMismatch {
        category_id: i64,
        expected_ledger: String,
        expected_kind: String,
    },
    TransactionNotFound(i64),
    InvalidInput(String),
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::Db(e) => write!(f, "database error: {e}"),
            LedgerError::Io(e) => write!(f, "file error: {e}"),
            LedgerError::EmptySplits => write!(f, "a transaction needs at least one split"),
            LedgerError::SplitsDoNotSum { amount_cents, sum_cents } => write!(
                f,
                "splits sum to {sum_cents}c but the transaction is {amount_cents}c"
            ),
            LedgerError::SplitSignMismatch { split_amount_cents, transaction_amount_cents } => write!(
                f,
                "split of {split_amount_cents}c has the wrong sign for a {transaction_amount_cents}c transaction"
            ),
            LedgerError::InvalidTransfer(msg) => write!(f, "invalid transfer: {msg}"),
            LedgerError::CategoryNotFound(id) => write!(f, "category {id} not found"),
            LedgerError::CategoryMismatch { category_id, expected_ledger, expected_kind } => write!(
                f,
                "category {category_id} does not belong to the {expected_ledger} ledger as a {expected_kind} category"
            ),
            LedgerError::TransactionNotFound(id) => write!(f, "transaction {id} not found"),
            LedgerError::InvalidInput(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for LedgerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LedgerError::Db(e) => Some(e),
            LedgerError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for LedgerError {
    fn from(e: rusqlite::Error) -> Self {
        LedgerError::Db(e)
    }
}

impl From<std::io::Error> for LedgerError {
    fn from(e: std::io::Error) -> Self {
        LedgerError::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, LedgerError>;
