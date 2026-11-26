//! Tooltip content registry — the single source of plain-language copy.
//! Every option, toggle and export shows a question-mark tooltip with:
//! what it does, why you would use it, and when you would not.
//! NZ spelling throughout.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tooltip {
    pub id: String,
    pub title: String,
    /// What it does, in simple terms.
    pub what: String,
    /// Why you would use it.
    pub why: String,
    /// When you would not.
    pub when_not: String,
}

const TOOLTIPS_JSON: &str = include_str!("tooltips.json");

/// Parse and return the full registry. Panics only if the bundled JSON is
/// malformed, which the phase-0 test suite guards against.
pub fn registry() -> Vec<Tooltip> {
    serde_json::from_str(TOOLTIPS_JSON).expect("tooltips.json must be valid")
}

/// Look up one tooltip by id.
pub fn get(id: &str) -> Option<Tooltip> {
    registry().into_iter().find(|t| t.id == id)
}
