use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PerspectiveKind {
    Personal,
    Business,
    Combined,
}

/// Totals for one perspective. Transfers are cash movements, not income/expense:
/// they never appear in `income_cents`/`expense_cents`, only in the transfer fields.
/// In the combined perspective, internal transfers cancel out.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Perspective {
    pub kind: PerspectiveKind,
    pub income_cents: i64,
    /// Negative (money out).
    pub expense_cents: i64,
    pub transfer_in_cents: i64,
    pub transfer_out_cents: i64,
    /// income + expense + transfer_in - transfer_out
    pub net_cents: i64,
}
