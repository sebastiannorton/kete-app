use serde::{Deserialize, Serialize};

/// A receipt photo/PDF stored in the local attachments folder and referenced by the ledger.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: i64,
    pub transaction_id: i64,
    /// Path relative to the user-chosen attachments root (e.g. "2026/11/<uuid>_receipt.pdf").
    pub file_path: String,
    pub original_name: String,
    pub mime_type: Option<String>,
    pub size_bytes: i64,
    pub added_at: String,
}
