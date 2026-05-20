use crate::database::{migrations::run_migrations, seed::seed_database};
use rusqlite::Connection;
use std::fs;
use tauri::{AppHandle, Manager};

pub fn initialize_database(app_handle: &AppHandle) -> Result<Connection, Box<dyn std::error::Error>> {
    // Initializes the local SQLite database inside Tauri's app data directory.
    let app_dir = app_handle.path().app_data_dir()?;
    fs::create_dir_all(&app_dir)?;

    let database_path = app_dir.join("loja_motoboy_sd.sqlite");
    let connection = Connection::open(database_path)?;
    connection.pragma_update(None, "foreign_keys", "ON")?;

    run_migrations(&connection)?;
    seed_database(&connection)?;

    Ok(connection)
}
