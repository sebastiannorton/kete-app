use super::category::Ledger;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    Expense,
    Income,
    Transfer,
}

impl TransactionType {
    pub fn as_str(self) -> &'static str {
        match self {
            TransactionType::Expense => "expense",
            TransactionType::Income => "income",
            TransactionType::Transfer => "transfer",
        }
    }

    pub fn parse(s: &str) -> Option<TransactionType> {
        match s {
            "expense" => Some(TransactionType::Expense),
            "income" => Some(TransactionType::Income),
            "transfer" => Some(TransactionType::Transfer),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: i64,
    pub date: NaiveDate,
    pub description: String,
    /// Signed cents: negative = money out (expense), positive = money in (income).
    /// Transfers store the positive magnitude.
    pub amount_cents: i64,
    #[serde(rename = "type")]
    pub r#type: TransactionType,
    pub transfer_from: Option<Ledger>,
    pub transfer_to: Option<Ledger>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Split {
    pub id: i64,
    pub transaction_id: i64,
    pub ledger: Ledger,
    pub category_id: Option<i64>,
    /// Signed cents, same sign as the parent transaction.
    pub amount_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionWithSplits {
    pub transaction: Transaction,
    pub splits: Vec<Split>,
}

/// One part of a split transaction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSplit {
    pub ledger: Ledger,
    pub category_id: Option<i64>,
    pub amount_cents: i64,
}

/// Fast capture: a basic transaction in one call (single split, no categories required).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickCapture {
    pub date: NaiveDate,
    pub description: String,
    /// Signed cents; sign decides expense vs income.
    pub amount_cents: i64,
    pub ledger: Ledger,
    pub category_id: Option<i64>,
    pub note: Option<String>,
}

/// One statement line divided across ledgers and categories.
/// `splits` must sum exactly to `amount_cents`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitCapture {
    pub date: NaiveDate,
    pub description: String,
    /// Signed cents; sign decides expense vs income.
    pub amount_cents: i64,
    pub note: Option<String>,
    pub splits: Vec<NewSplit>,
}
