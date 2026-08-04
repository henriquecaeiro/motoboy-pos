mod commands;
mod database;
mod integrations;
mod models;
mod repositories;
mod services;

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
            commands::dashboard_commands::get_dashboard_metrics,
            commands::motostock_commands::get_motostock_settings,
            commands::motostock_commands::update_motostock_settings,
            commands::motostock_commands::check_motostock_connection,
            commands::motostock_commands::get_motostock_catalog,
            commands::motostock_commands::get_motostock_product_mappings,
            commands::motostock_commands::get_motostock_unmapped_products,
            commands::motostock_commands::save_motostock_product_mapping,
            commands::motostock_commands::delete_motostock_product_mapping,
            commands::motostock_commands::get_motostock_sync_status,
            commands::motostock_commands::sync_motostock_pending,
            commands::motostock_commands::retry_motostock_failed,
            commands::motostock_commands::backfill_motostock_history,
            commands::motostock_commands::queue_current_inventory_snapshots,
            commands::motostock_commands::get_motostock_recommendations,
            commands::motostock_commands::refresh_motostock_recommendations,
            commands::motostock_commands::get_motostock_recommendation_summary,
            commands::motostock_commands::predict_motostock_demand,
            commands::motostock_commands::ask_motostock_assistant
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Loja do Motoboy SD POS");
}
