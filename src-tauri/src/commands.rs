//! Tauri commands — the IPC surface the frontend calls. Thin wrappers over the
//! domain modules; all fallible work returns Result<_, String>.

use crate::settings::{self, Mode, Settings};
use crate::settings::tooltips::{self, Tooltip};
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::State;

pub struct AppState {
    pub conn: Mutex<Connection>,
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    settings::get_settings(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    settings::set_setting(&conn, &key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_mode(state: State<'_, AppState>, mode: Mode) -> Result<(), String> {
    set_setting(state, settings::KEY_MODE.into(), mode.as_str().into())
}

#[tauri::command]
pub fn get_tooltips() -> Vec<Tooltip> {
    tooltips::registry()
}
