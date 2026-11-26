//! The three perspectives: personal, business, and combined position.
//! Transfers are excluded from income/expense and cancel out in combined.

use super::capture;
use super::error::Result;
use crate::models::{
    Ledger, Perspective, PerspectiveKind, TransactionWithSplits,
};
use rusqlite::{params, Connection};

pub fn perspective(conn: &Connection, ledger: Ledger) -> Result<Perspective> {
    let (income, expense): (i64, i64) = conn.query_row(
        "SELECT
             COALESCE(SUM(CASE WHEN t.type = 'income'  THEN s.amount_cents ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN t.type = 'expense' THEN s.amount_cents ELSE 0 END), 0)
         FROM splits s JOIN transactions t ON t.id = s.transaction_id
         WHERE s.ledger = ?1",
        [ledger.as_str()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (tin, tout): (i64, i64) = conn.query_row(
        "SELECT
             COALESCE(SUM(CASE WHEN transfer_to   = ?1 THEN amount_cents ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN transfer_from = ?1 THEN amount_cents ELSE 0 END), 0)
         FROM transactions
         WHERE type = 'transfer' AND (transfer_from = ?1 OR transfer_to = ?1)",
        [ledger.as_str()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let kind = match ledger {
        Ledger::Personal => PerspectiveKind::Personal,
        Ledger::Business => PerspectiveKind::Business,
    };
    Ok(Perspective {
        kind,
        income_cents: income,
        expense_cents: expense,
        transfer_in_cents: tin,
        transfer_out_cents: tout,
        net_cents: income + expense + tin - tout,
    })
}

/// Combined position: both ledgers summed. Internal transfers cancel out.
pub fn combined(conn: &Connection) -> Result<Perspective> {
    let (income, expense): (i64, i64) = conn.query_row(
        "SELECT
             COALESCE(SUM(CASE WHEN t.type = 'income'  THEN s.amount_cents ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN t.type = 'expense' THEN s.amount_cents ELSE 0 END), 0)
         FROM splits s JOIN transactions t ON t.id = s.transaction_id",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (tin, tout): (i64, i64) = conn.query_row(
        "SELECT
             COALESCE(SUM(CASE WHEN type = 'transfer' THEN amount_cents ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN type = 'transfer' THEN amount_cents ELSE 0 END), 0)
         FROM transactions WHERE type = 'transfer'",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(Perspective {
        kind: PerspectiveKind::Combined,
        income_cents: income,
        expense_cents: expense,
        transfer_in_cents: tin,
        transfer_out_cents: tout,
        net_cents: income + expense, // tin == tout in combined, so they cancel
    })
}

/// Transactions visible in one ledger: anything with a split in it, plus any
/// transfer touching it. Splits are filtered to that ledger.
pub fn transactions_for(
    conn: &Connection,
    ledger: Ledger,
    limit: i64,
) -> Result<Vec<TransactionWithSplits>> {
    let mut stmt = conn.prepare(
        "SELECT id, date, description, amount_cents, type, transfer_from, transfer_to, note, created_at
         FROM transactions t
         WHERE EXISTS (SELECT 1 FROM splits s WHERE s.transaction_id = t.id AND s.ledger = ?1)
            OR (t.type = 'transfer' AND (t.transfer_from = ?1 OR t.transfer_to = ?1))
         ORDER BY t.date DESC, t.id DESC
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![ledger.as_str(), limit], capture::row_to_transaction)?;
    let mut out = Vec::new();
    for row in rows {
        let t = row?;
        let mut splits = capture::splits_for(conn, t.id)?;
        if t.r#type != crate::models::TransactionType::Transfer {
            splits.retain(|s| s.ledger == ledger);
        } else {
            splits.clear();
        }
        out.push(TransactionWithSplits {
            transaction: t,
            splits,
        });
    }
    Ok(out)
}
