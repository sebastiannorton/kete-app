use serde::{Deserialize, Serialize};
use std::fmt;

/// The two ledgers. Every split belongs to exactly one of them; the combined
/// perspective is derived by summing both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ledger {
    Personal,
    Business,
}

impl Ledger {
    pub fn as_str(self) -> &'static str {
        match self {
            Ledger::Personal => "personal",
            Ledger::Business => "business",
        }
    }

    pub fn parse(s: &str) -> Option<Ledger> {
        match s {
            "personal" => Some(Ledger::Personal),
            "business" => Some(Ledger::Business),
            _ => None,
        }
    }
}

impl fmt::Display for Ledger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CategoryKind {
    Income,
    Expense,
}

impl CategoryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CategoryKind::Income => "income",
            CategoryKind::Expense => "expense",
        }
    }

    pub fn parse(s: &str) -> Option<CategoryKind> {
        match s {
            "income" => Some(CategoryKind::Income),
            "expense" => Some(CategoryKind::Expense),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub ledger: Ledger,
    pub kind: CategoryKind,
    pub ir3_code: Option<String>,
}
