use tauri::State;

use crate::integrations::motostock::models::{
    AssistantResponse, MotoStockProductCatalog, PredictionResponse, RecommendationsResponse,
    RecommendationsSummary, RefreshResponse,
};
use crate::models::motostock::{
    MotoStockBackfillResult, MotoStockConnectionStatus, MotoStockForecastInput,
    MotoStockProductMapping, MotoStockProductMappingInput, MotoStockSettings,
    MotoStockSettingsInput, MotoStockSyncResult, MotoStockSyncStatus,
};
use crate::services::motostock_service;
use crate::AppState;

#[tauri::command]
pub fn get_motostock_settings(state: State<'_, AppState>) -> Result<MotoStockSettings, String> {
    motostock_service::get_settings(&state)
}

#[tauri::command]
pub fn update_motostock_settings(
    state: State<'_, AppState>,
    input: MotoStockSettingsInput,
) -> Result<MotoStockSettings, String> {
    motostock_service::update_settings(&state, input)
}

#[tauri::command]
pub fn check_motostock_connection(
    state: State<'_, AppState>,
) -> Result<MotoStockConnectionStatus, String> {
    motostock_service::check_connection(&state)
}

#[tauri::command]
pub fn get_motostock_catalog(
    state: State<'_, AppState>,
) -> Result<MotoStockProductCatalog, String> {
    motostock_service::get_catalog(&state)
}

#[tauri::command]
pub fn get_motostock_product_mappings(
    state: State<'_, AppState>,
) -> Result<Vec<MotoStockProductMapping>, String> {
    motostock_service::list_mappings(&state)
}

#[tauri::command]
pub fn get_motostock_unmapped_products(
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::product::Product>, String> {
    motostock_service::list_unmapped_products(&state)
}

#[tauri::command]
pub fn save_motostock_product_mapping(
    state: State<'_, AppState>,
    input: MotoStockProductMappingInput,
) -> Result<MotoStockProductMapping, String> {
    motostock_service::save_mapping(&state, input)
}

#[tauri::command]
pub fn delete_motostock_product_mapping(
    state: State<'_, AppState>,
    local_product_id: i64,
) -> Result<(), String> {
    motostock_service::delete_mapping(&state, local_product_id)
}

#[tauri::command]
pub fn get_motostock_sync_status(
    state: State<'_, AppState>,
) -> Result<MotoStockSyncStatus, String> {
    motostock_service::get_sync_status(&state)
}

#[tauri::command]
pub fn sync_motostock_pending(state: State<'_, AppState>) -> Result<MotoStockSyncResult, String> {
    motostock_service::sync_pending(&state)
}

#[tauri::command]
pub fn retry_motostock_failed(state: State<'_, AppState>) -> Result<MotoStockSyncResult, String> {
    motostock_service::retry_failed(&state)
}

#[tauri::command]
pub fn backfill_motostock_history(
    state: State<'_, AppState>,
) -> Result<MotoStockBackfillResult, String> {
    motostock_service::backfill_history(&state)
}

#[tauri::command]
pub fn queue_current_inventory_snapshots(
    state: State<'_, AppState>,
) -> Result<MotoStockBackfillResult, String> {
    motostock_service::queue_current_inventory(&state)
}

#[tauri::command]
pub fn get_motostock_recommendations(
    state: State<'_, AppState>,
    horizon_days: Option<i64>,
) -> Result<Option<RecommendationsResponse>, String> {
    motostock_service::get_latest_recommendations(&state, horizon_days)
}

#[tauri::command]
pub fn refresh_motostock_recommendations(
    state: State<'_, AppState>,
    horizon_days: i64,
) -> Result<RefreshResponse, String> {
    motostock_service::refresh_recommendations(&state, horizon_days)
}

#[tauri::command]
pub fn get_motostock_recommendation_summary(
    state: State<'_, AppState>,
    horizon_days: i64,
) -> Result<RecommendationsSummary, String> {
    motostock_service::get_summary(&state, horizon_days)
}

#[tauri::command]
pub fn predict_motostock_demand(
    state: State<'_, AppState>,
    input: MotoStockForecastInput,
) -> Result<PredictionResponse, String> {
    motostock_service::predict(&state, input)
}

#[tauri::command]
pub fn ask_motostock_assistant(
    state: State<'_, AppState>,
    message: String,
) -> Result<AssistantResponse, String> {
    motostock_service::ask_assistant(&state, message)
}
