mod commands;
mod database;
mod models;
mod repositories;

use database::connection::initialize_database;
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub db: Mutex<rusqlite::Connection>,
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let connection = initialize_database(app.handle())?;
            app.manage(AppState {
                db: Mutex::new(connection),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::product_commands::list_products,
            commands::product_commands::create_product,
            commands::product_commands::update_product,
            commands::product_commands::deactivate_product,
            commands::sale_commands::search_sale_products,
            commands::sale_commands::create_sale,
            commands::stock_commands::list_stock,
            commands::stock_commands::adjust_stock,
            commands::stock_commands::list_stock_movements,
            commands::dashboard_commands::get_dashboard_metrics
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Loja do Motoboy SD POS");
}
