use crate::{
    models::{product::Product, sale::{SaleInput, SaleReceipt}},
    repositories::{product_repository, sale_repository},
    AppState,
};
use tauri::State;

#[tauri::command]
pub fn search_sale_products(
    state: State<'_, AppState>,
    search: Option<String>,
) -> Result<Vec<Product>, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    product_repository::search_active_products(&connection, search)
}

#[tauri::command]
pub fn create_sale(state: State<'_, AppState>, input: SaleInput) -> Result<SaleReceipt, String> {
    let mut connection = state.db.lock().map_err(|error| error.to_string())?;
    sale_repository::create_sale(&mut connection, input)
}
