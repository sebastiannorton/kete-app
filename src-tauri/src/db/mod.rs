//! Connection handling and ordered migrations.
//!
//! Migration files live in `schema/` as numbered `.sql` files and are applied
//! in order, each in its own transaction, tracked in the `migrations` table.

use rusqlite::Connection;
use std::path::Path;

/// Ordered migration list: (name, SQL). The ordinal (1-based) is the version.
const MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("schema/001_init.sql")),
    ("002_seed_categories", include_str!("schema/002_seed_categories.sql")),
    ("003_settings", include_str!("schema/003_settings.sql")),
];

/// Open (creating if needed) a database file and apply pending migrations.
pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    init(&conn)?;
    Ok(conn)
}

/// Open an in-memory database (used by tests) and apply all migrations.
pub fn open_in_memory() -> rusqlite::Result<Connection> {
    let conn = Connection::open_in_memory()?;
    init(&conn)?;
    Ok(conn)
}

fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    apply_migrations(conn)?;
    Ok(())
}

/// Apply any migrations not yet recorded. Returns how many were applied.
pub fn apply_migrations(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS migrations (
            version     INTEGER PRIMARY KEY,
            name        TEXT NOT NULL,
            applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;
    let mut applied = 0;
    for (i, (name, sql)) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i64;
        let done: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM migrations WHERE version = ?1)",
            [version],
            |r| r.get(0),
        )?;
        if done {
            continue;
        }
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT INTO migrations (version, name) VALUES (?1, ?2)",
            rusqlite::params![version, name],
        )?;
        tx.commit()?;
        applied += 1;
    }
    Ok(applied)
}
