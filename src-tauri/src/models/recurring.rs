use super::category::Ledger;
use super::transaction::TransactionType;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Frequency {
    Weekly,
    Fortnightly,
    Monthly,
    Yearly,
}

impl Frequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Frequency::Weekly => "weekly",
            Frequency::Fortnightly => "fortnightly",
            Frequency::Monthly => "monthly",
            Frequency::Yearly => "yearly",
        }
    }

    pub fn parse(s: &str) -> Option<Frequency> {
        match s {
            "weekly" => Some(Frequency::Weekly),
            "fortnightly" => Some(Frequency::Fortnightly),
            "monthly" => Some(Frequency::Monthly),
            "yearly" => Some(Frequency::Yearly),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recurring {
    pub id: i64,
    pub description: String,
    /// Signed cents, like transactions.
    pub amount_cents: i64,
    #[serde(rename = "type")]
    pub r#type: TransactionType, // expense or income only
    pub ledger: Ledger,
    pub category_id: Option<i64>,
    pub frequency: Frequency,
    pub next_due_date: NaiveDate,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewRecurring {
    pub description: String,
    /// Signed cents; sign decides expense vs income.
    pub amount_cents: i64,
    #[serde(rename = "type")]
    pub r#type: TransactionType,
    pub ledger: Ledger,
    pub category_id: Option<i64>,
    pub frequency: Frequency,
    pub start_date: NaiveDate,
}

/// A recurring item that is due (or overdue) or coming up within a window.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurringDue {
    pub recurring: Recurring,
    /// Days until due from the as-of date; negative = overdue.
    pub due_in_days: i64,
}
