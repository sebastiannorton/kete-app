//! Drawings / transfers: a first-class transaction type that moves money between
//! the business and personal ledgers without counting as income or expense on
//! either side.

use super::capture;
use super::error::{LedgerError, Result};
use crate::models::{Ledger, Transaction, TransactionType};
use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTransfer {
    pub date: NaiveDate,
    /// Positive magnitude in cents.
    pub amount_cents: i64,
    pub from: Ledger,
    pub to: Ledger,
    pub description: String,
    pub note: Option<String>,
}

/// The transfer as seen from one ledger: signed amount is + into that ledger,
/// - out of it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferView {
    pub transaction: Transaction,
    pub signed_amount_cents: i64,
}

/// Record a transfer between the two ledgers.
pub fn record_transfer(conn: &Connection, t: &NewTransfer) -> Result<Transaction> {
    if t.amount_cents <= 0 {
        return Err(LedgerError::InvalidInput(
            "transfer amount must be positive".into(),
        ));
    }
    if t.from == t.to {
        return Err(LedgerError::InvalidTransfer(
            "from and to ledgers must differ".into(),
        ));
    }
    let id = capture::insert_transaction(
        conn,
        &t.date,
        &t.description,
        t.amount_cents,
        TransactionType::Transfer,
        Some(t.from),
        Some(t.to),
        t.note.as_deref(),
    )?;
    capture::get_transaction(conn, id)?.ok_or(LedgerError::TransactionNotFound(id))
}

/// Paying yourself: business -> personal.
pub fn record_drawing(
    conn: &Connection,
    date: NaiveDate,
    amount_cents: i64,
    note: Option<String>,
) -> Result<Transaction> {
    record_transfer(
        conn,
        &NewTransfer {
            date,
            amount_cents,
            from: Ledger::Business,
            to: Ledger::Personal,
            description: "Drawing (business to personal)".into(),
            note,
        },
    )
}

/// All transfers touching a ledger, newest first, each signed for that ledger.
pub fn transfers_for(conn: &Connection, ledger: Ledger, limit: i64) -> Result<Vec<TransferView>> {
    let mut stmt = conn.prepare(
        "SELECT id, date, description, amount_cents, type, transfer_from, transfer_to, note, created_at
         FROM transactions
         WHERE type = 'transfer' AND (transfer_from = ?1 OR transfer_to = ?1)
         ORDER BY date DESC, id DESC
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![ledger.as_str(), limit], capture::row_to_transaction)?;
    let mut out = Vec::new();
    for row in rows {
        let t = row?;
        let signed = if t.transfer_to == Some(ledger) {
            t.amount_cents
        } else {
            -t.amount_cents
        };
        out.push(TransferView {
            transaction: t,
            signed_amount_cents: signed,
        });
    }
    Ok(out)
}
