use tauri::Manager;

pub mod commands;
pub mod db;
pub mod ledger;
pub mod models;
pub mod settings;

/// Tauri 2 entry point. The database lives in the OS app-data dir as a single
/// SQLite file; migrations run on open.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("kete.db");
            let conn = db::open(&db_path)?;
            app.manage(commands::AppState {
                conn: std::sync::Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::set_setting,
            commands::set_mode,
            commands::get_tooltips,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Kete");
}
