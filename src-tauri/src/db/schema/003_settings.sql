-- 003_settings: key/value settings. Mode + toggles persist here; hide-don't-remove
-- means toggling a feature off never deletes its data.

CREATE TABLE settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL,
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
