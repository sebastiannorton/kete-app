//! Recurring transactions (rent, subscriptions, insurance) with due-date
//! visibility and posting of due items into the ledger.

use super::capture;
use super::error::{LedgerError, Result};
use crate::models::{
    Frequency, Ledger, NewRecurring, QuickCapture, Recurring, RecurringDue, TransactionType,
    TransactionWithSplits,
};
use chrono::{Duration, Months, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};

pub fn create_recurring(conn: &Connection, n: &NewRecurring) -> Result<Recurring> {
    if n.amount_cents == 0 {
        return Err(LedgerError::InvalidInput("amount must be non-zero".into()));
    }
    if n.r#type == TransactionType::Transfer {
        return Err(LedgerError::InvalidInput(
            "recurring items cannot be transfers".into(),
        ));
    }
    debug_assert_eq!(capture::transaction_type_for(n.amount_cents), n.r#type);
    capture::check_category(conn, n.category_id, n.ledger, n.r#type)?;
    conn.execute(
        "INSERT INTO recurring (description, amount_cents, type, ledger, category_id, frequency, next_due_date, active)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1)",
        params![
            n.description,
            n.amount_cents,
            n.r#type.as_str(),
            n.ledger.as_str(),
            n.category_id,
            n.frequency.as_str(),
            n.start_date,
        ],
    )?;
    let id = conn.last_insert_rowid();
    get(conn, id)?.ok_or(LedgerError::InvalidInput("recurring insert failed".into()))
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<Recurring>> {
    Ok(conn
        .query_row(
            "SELECT id, description, amount_cents, type, ledger, category_id, frequency, next_due_date, active
             FROM recurring WHERE id = ?1",
            [id],
            row_to_recurring,
        )
        .optional()?)
}

/// Active recurring items due on or before `as_of + within_days`, ordered by due date.
/// `due_in_days` is negative for overdue items.
pub fn due_recurring(conn: &Connection, as_of: NaiveDate, within_days: i64) -> Result<Vec<RecurringDue>> {
    let cutoff = as_of + Duration::days(within_days);
    let mut stmt = conn.prepare(
        "SELECT id, description, amount_cents, type, ledger, category_id, frequency, next_due_date, active
         FROM recurring
         WHERE active = 1 AND next_due_date <= ?1
         ORDER BY next_due_date, id",
    )?;
    let rows = stmt.query_map([cutoff], row_to_recurring)?;
    let mut out = Vec::new();
    for row in rows {
        let r = row?;
        out.push(RecurringDue {
            due_in_days: (r.next_due_date - as_of).num_days(),
            recurring: r,
        });
    }
    Ok(out)
}

/// Post every active recurring item whose next due date has passed, creating a
/// real transaction in its ledger, and advance the next due date past `as_of`.
/// Returns the transactions created.
pub fn post_due_recurring(conn: &Connection, as_of: NaiveDate) -> Result<Vec<TransactionWithSplits>> {
    let mut stmt = conn.prepare(
        "SELECT id, description, amount_cents, type, ledger, category_id, frequency, next_due_date, active
         FROM recurring
         WHERE active = 1 AND next_due_date <= ?1
         ORDER BY next_due_date, id",
    )?;
    let rows = stmt.query_map([as_of], row_to_recurring)?;
    let due: Vec<Recurring> = rows.collect::<std::result::Result<_, _>>()?;

    let mut posted = Vec::new();
    for r in due {
        let txn = capture::quick_capture(
            conn,
            &QuickCapture {
                date: r.next_due_date,
                description: r.description.clone(),
                amount_cents: r.amount_cents,
                ledger: r.ledger,
                category_id: r.category_id,
                note: Some("recurring".into()),
            },
        )?;
        let mut next = r.next_due_date;
        while next <= as_of {
            next = advance(next, r.frequency);
        }
        conn.execute(
            "UPDATE recurring SET next_due_date = ?1 WHERE id = ?2",
            params![next, r.id],
        )?;
        posted.push(txn);
    }
    Ok(posted)
}

fn advance(date: NaiveDate, freq: Frequency) -> NaiveDate {
    match freq {
        Frequency::Weekly => date + Duration::days(7),
        Frequency::Fortnightly => date + Duration::days(14),
        Frequency::Monthly => date.checked_add_months(Months::new(1)).unwrap_or(date),
        Frequency::Yearly => date.checked_add_months(Months::new(12)).unwrap_or(date),
    }
}

fn row_to_recurring(r: &rusqlite::Row) -> rusqlite::Result<Recurring> {
    Ok(Recurring {
        id: r.get(0)?,
        description: r.get(1)?,
        amount_cents: r.get(2)?,
        r#type: TransactionType::parse(&r.get::<_, String>(3)?).unwrap(),
        ledger: Ledger::parse(&r.get::<_, String>(4)?).unwrap(),
        category_id: r.get(5)?,
        frequency: Frequency::parse(&r.get::<_, String>(6)?).unwrap(),
        next_due_date: r.get(7)?,
        active: r.get::<_, i64>(8)? != 0,
    })
}
