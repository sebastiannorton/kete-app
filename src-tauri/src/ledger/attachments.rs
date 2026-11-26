//! Receipt attachments: files copied into a local attachments folder and
//! referenced from the ledger by relative path.

use super::capture;
use super::error::{LedgerError, Result};
use crate::models::Attachment;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};

/// Copy `source` into `<root>/<YYYY>/<MM>/<uuid>_<name>.<ext>` and record it
/// against the transaction. Returns the attachment row.
pub fn add_attachment(
    conn: &Connection,
    root: &Path,
    transaction_id: i64,
    source: &Path,
    original_name: &str,
    mime_type: Option<&str>,
) -> Result<Attachment> {
    let txn = capture::get_transaction(conn, transaction_id)?
        .ok_or(LedgerError::TransactionNotFound(transaction_id))?;
    let meta = std::fs::metadata(source)?;
    let stem = sanitise(
        Path::new(original_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("receipt"),
    );
    let ext = Path::new(original_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin");
    let rel = format!(
        "{}/{}/{}_{}.{}",
        txn.date.format("%Y"),
        txn.date.format("%m"),
        uuid::Uuid::new_v4(),
        stem,
        ext
    );
    let dest = root.join(&rel);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(source, &dest)?;
    conn.execute(
        "INSERT INTO attachments (transaction_id, file_path, original_name, mime_type, size_bytes)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![transaction_id, rel, original_name, mime_type, meta.len() as i64],
    )?;
    let id = conn.last_insert_rowid();
    get(conn, id)?.ok_or(LedgerError::TransactionNotFound(id))
}

pub fn attachments_for(conn: &Connection, transaction_id: i64) -> Result<Vec<Attachment>> {
    let mut stmt = conn.prepare(
        "SELECT id, transaction_id, file_path, original_name, mime_type, size_bytes, added_at
         FROM attachments WHERE transaction_id = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map([transaction_id], row_to_attachment)?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<Attachment>> {
    Ok(conn
        .query_row(
            "SELECT id, transaction_id, file_path, original_name, mime_type, size_bytes, added_at
             FROM attachments WHERE id = ?1",
            [id],
            row_to_attachment,
        )
        .optional()?)
}

/// Absolute path of an attachment given the attachments root.
pub fn resolve(root: &Path, file_path: &str) -> PathBuf {
    root.join(file_path)
}

fn row_to_attachment(r: &rusqlite::Row) -> rusqlite::Result<Attachment> {
    Ok(Attachment {
        id: r.get(0)?,
        transaction_id: r.get(1)?,
        file_path: r.get(2)?,
        original_name: r.get(3)?,
        mime_type: r.get(4)?,
        size_bytes: r.get(5)?,
        added_at: r.get(6)?,
    })
}

fn sanitise(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "receipt".to_string()
    } else {
        cleaned
    }
}
