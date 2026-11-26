//! Transaction capture: quick capture (single split) and split capture
//! (one statement line divided across ledgers and categories).

use super::error::{LedgerError, Result};
use crate::models::{
    Ledger, NewSplit, QuickCapture, Split, SplitCapture, Transaction, TransactionType,
    TransactionWithSplits,
};
use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};

pub fn transaction_type_for(amount_cents: i64) -> TransactionType {
    if amount_cents < 0 {
        TransactionType::Expense
    } else {
        TransactionType::Income
    }
}

fn expected_kind(ty: TransactionType) -> Result<&'static str> {
    match ty {
        TransactionType::Expense => Ok("expense"),
        TransactionType::Income => Ok("income"),
        TransactionType::Transfer => Err(LedgerError::InvalidInput(
            "transfers have no category".into(),
        )),
    }
}

/// A category, when given, must belong to the split's ledger and match the
/// transaction's income/expense kind.
pub(crate) fn check_category(
    conn: &Connection,
    category_id: Option<i64>,
    ledger: Ledger,
    ty: TransactionType,
) -> Result<()> {
    let Some(id) = category_id else { return Ok(()) };
    let kind = expected_kind(ty)?;
    let row = conn
        .query_row(
            "SELECT ledger, kind FROM categories WHERE id = ?1",
            [id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    match row {
        None => Err(LedgerError::CategoryNotFound(id)),
        Some((l, k)) if l == ledger.as_str() && k == kind => Ok(()),
        Some(_) => Err(LedgerError::CategoryMismatch {
            category_id: id,
            expected_ledger: ledger.to_string(),
            expected_kind: kind.into(),
        }),
    }
}

/// Fast capture: one call creates the transaction and its single split.
/// Sign of `amount_cents` decides expense vs income.
pub fn quick_capture(conn: &Connection, cap: &QuickCapture) -> Result<TransactionWithSplits> {
    split_capture(
        conn,
        &SplitCapture {
            date: cap.date,
            description: cap.description.clone(),
            amount_cents: cap.amount_cents,
            note: cap.note.clone(),
            splits: vec![NewSplit {
                ledger: cap.ledger,
                category_id: cap.category_id,
                amount_cents: cap.amount_cents,
            }],
        },
    )
}

/// Split capture: validates that splits sum exactly to the transaction amount
/// and that every sign matches, then inserts atomically.
pub fn split_capture(conn: &Connection, cap: &SplitCapture) -> Result<TransactionWithSplits> {
    if cap.amount_cents == 0 {
        return Err(LedgerError::InvalidInput("amount must be non-zero".into()));
    }
    if cap.splits.is_empty() {
        return Err(LedgerError::EmptySplits);
    }
    let sum: i64 = cap.splits.iter().map(|s| s.amount_cents).sum();
    if sum != cap.amount_cents {
        return Err(LedgerError::SplitsDoNotSum {
            amount_cents: cap.amount_cents,
            sum_cents: sum,
        });
    }
    let ty = transaction_type_for(cap.amount_cents);
    for s in &cap.splits {
        if s.amount_cents == 0 || s.amount_cents.signum() != cap.amount_cents.signum() {
            return Err(LedgerError::SplitSignMismatch {
                split_amount_cents: s.amount_cents,
                transaction_amount_cents: cap.amount_cents,
            });
        }
        check_category(conn, s.category_id, s.ledger, ty)?;
    }

    let tx = conn.unchecked_transaction()?;
    let id = insert_transaction(
        &tx,
        &cap.date,
        &cap.description,
        cap.amount_cents,
        ty,
        None,
        None,
        cap.note.as_deref(),
    )?;
    let mut splits = Vec::with_capacity(cap.splits.len());
    for s in &cap.splits {
        tx.execute(
            "INSERT INTO splits (transaction_id, ledger, category_id, amount_cents)
             VALUES (?1, ?2, ?3, ?4)",
            params![id, s.ledger.as_str(), s.category_id, s.amount_cents],
        )?;
        splits.push(Split {
            id: tx.last_insert_rowid(),
            transaction_id: id,
            ledger: s.ledger,
            category_id: s.category_id,
            amount_cents: s.amount_cents,
        });
    }
    tx.commit()?;

    let transaction = get_transaction(conn, id)?.ok_or(LedgerError::TransactionNotFound(id))?;
    Ok(TransactionWithSplits { transaction, splits })
}

pub fn insert_transaction(
    conn: &Connection,
    date: &NaiveDate,
    description: &str,
    amount_cents: i64,
    ty: TransactionType,
    from: Option<Ledger>,
    to: Option<Ledger>,
    note: Option<&str>,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO transactions (date, description, amount_cents, type, transfer_from, transfer_to, note)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            date,
            description,
            amount_cents,
            ty.as_str(),
            from.map(|l| l.as_str()),
            to.map(|l| l.as_str()),
            note,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_transaction(conn: &Connection, id: i64) -> Result<Option<Transaction>> {
    Ok(conn
        .query_row(
            "SELECT id, date, description, amount_cents, type, transfer_from, transfer_to, note, created_at
             FROM transactions WHERE id = ?1",
            [id],
            row_to_transaction,
        )
        .optional()?)
}

pub fn splits_for(conn: &Connection, transaction_id: i64) -> Result<Vec<Split>> {
    let mut stmt = conn.prepare(
        "SELECT id, transaction_id, ledger, category_id, amount_cents
         FROM splits WHERE transaction_id = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map([transaction_id], |r| {
        Ok(Split {
            id: r.get(0)?,
            transaction_id: r.get(1)?,
            ledger: Ledger::parse(&r.get::<_, String>(2)?).unwrap(),
            category_id: r.get(3)?,
            amount_cents: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

pub fn row_to_transaction(r: &rusqlite::Row) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: r.get(0)?,
        date: r.get(1)?,
        description: r.get(2)?,
        amount_cents: r.get(3)?,
        r#type: TransactionType::parse(&r.get::<_, String>(4)?).unwrap(),
        transfer_from: r
            .get::<_, Option<String>>(5)?
            .and_then(|s| Ledger::parse(&s)),
        transfer_to: r
            .get::<_, Option<String>>(6)?
            .and_then(|s| Ledger::parse(&s)),
        note: r.get(7)?,
        created_at: r.get(8)?,
    })
}
