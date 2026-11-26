//! Settings and mode framework: Simple/Advanced mode, invoicing and GST toggles,
//! and user-chosen local folders. Persisted in the `settings` table.
//! Rule: hide, never remove — a disabled feature keeps its data.

pub mod tooltips;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Simple,
    Advanced,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Simple => "simple",
            Mode::Advanced => "advanced",
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "simple" => Some(Mode::Simple),
            "advanced" => Some(Mode::Advanced),
            _ => None,
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// None until first run (onboarding chooses it).
    pub mode: Option<Mode>,
    pub invoicing_enabled: bool,
    pub gst_registered: bool,
    pub attachments_root: Option<String>,
    pub invoice_archive_root: Option<String>,
    pub backup_root: Option<String>,
    pub trading_name: Option<String>,
    pub gst_number: Option<String>,
}

pub const KEY_MODE: &str = "mode";
pub const KEY_INVOICING: &str = "invoicing_enabled";
pub const KEY_GST: &str = "gst_registered";
pub const KEY_ATTACHMENTS_ROOT: &str = "attachments_root";
pub const KEY_INVOICE_ARCHIVE_ROOT: &str = "invoice_archive_root";
pub const KEY_BACKUP_ROOT: &str = "backup_root";
pub const KEY_TRADING_NAME: &str = "trading_name";
pub const KEY_GST_NUMBER: &str = "gst_number";

const KNOWN_KEYS: &[&str] = &[
    KEY_MODE,
    KEY_INVOICING,
    KEY_GST,
    KEY_ATTACHMENTS_ROOT,
    KEY_INVOICE_ARCHIVE_ROOT,
    KEY_BACKUP_ROOT,
    KEY_TRADING_NAME,
    KEY_GST_NUMBER,
];

#[derive(Debug)]
pub enum SettingsError {
    UnknownKey(String),
    InvalidValue { key: String, value: String, expected: String },
    Db(rusqlite::Error),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SettingsError::UnknownKey(k) => write!(f, "unknown setting key: {k}"),
            SettingsError::InvalidValue { key, value, expected } => {
                write!(f, "invalid value {value:?} for {key}: expected {expected}")
            }
            SettingsError::Db(e) => write!(f, "database error: {e}"),
        }
    }
}

impl std::error::Error for SettingsError {}
impl From<rusqlite::Error> for SettingsError {
    fn from(e: rusqlite::Error) -> Self {
        SettingsError::Db(e)
    }
}

pub type Result<T> = std::result::Result<T, SettingsError>;

fn get_raw(conn: &Connection, key: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [key],
            |r| r.get(0),
        )
        .optional()?)
}

fn validate(key: &str, value: &str) -> Result<()> {
    match key {
        KEY_MODE => {
            if Mode::parse(value).is_none() {
                return Err(SettingsError::InvalidValue {
                    key: key.into(),
                    value: value.into(),
                    expected: "\"simple\" or \"advanced\"".into(),
                });
            }
        }
        KEY_INVOICING | KEY_GST => {
            if value != "0" && value != "1" {
                return Err(SettingsError::InvalidValue {
                    key: key.into(),
                    value: value.into(),
                    expected: "\"0\" or \"1\"".into(),
                });
            }
        }
        _ => {}
    }
    Ok(())
}

/// Set a setting (validated). Unknown keys are rejected.
pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Result<()> {
    if !KNOWN_KEYS.contains(&key) {
        return Err(SettingsError::UnknownKey(key.into()));
    }
    validate(key, value)?;
    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        params![key, value],
    )?;
    Ok(())
}

fn get_bool(conn: &Connection, key: &str, default: bool) -> Result<bool> {
    Ok(match get_raw(conn, key)? {
        Some(v) => v == "1",
        None => default,
    })
}

/// Read all settings, applying defaults (mode unset = onboarding not done yet).
pub fn get_settings(conn: &Connection) -> Result<Settings> {
    Ok(Settings {
        mode: get_raw(conn, KEY_MODE)?.and_then(|v| Mode::parse(&v)),
        invoicing_enabled: get_bool(conn, KEY_INVOICING, false)?,
        gst_registered: get_bool(conn, KEY_GST, false)?,
        attachments_root: get_raw(conn, KEY_ATTACHMENTS_ROOT)?,
        invoice_archive_root: get_raw(conn, KEY_INVOICE_ARCHIVE_ROOT)?,
        backup_root: get_raw(conn, KEY_BACKUP_ROOT)?,
        trading_name: get_raw(conn, KEY_TRADING_NAME)?,
        gst_number: get_raw(conn, KEY_GST_NUMBER)?,
    })
}
