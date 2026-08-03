use crate::{
    models::{
        product::Product,
        stock::{StockAdjustmentInput, StockMovement},
    },
    repositories::stock_repository,
    AppState,
};
use tauri::State;

#[tauri::command]
pub fn list_stock(
    state: State<'_, AppState>,
    search: Option<String>,
) -> Result<Vec<Product>, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    stock_repository::list_stock(&connection, search)
}

#[tauri::command]
pub fn adjust_stock(
    state: State<'_, AppState>,
    input: StockAdjustmentInput,
) -> Result<StockMovement, String> {
    let mut connection = state.db.lock().map_err(|error| error.to_string())?;
    stock_repository::adjust_stock(&mut connection, input)
}

#[tauri::command]
pub fn list_stock_movements(
    state: State<'_, AppState>,
    product_id: Option<i64>,
) -> Result<Vec<StockMovement>, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    stock_repository::list_stock_movements(&connection, product_id)
}
