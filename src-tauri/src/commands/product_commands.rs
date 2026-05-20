use crate::{
    models::product::{Product, ProductInput},
    repositories::product_repository,
    AppState,
};
use tauri::State;

#[tauri::command]
pub fn list_products(state: State<'_, AppState>, search: Option<String>) -> Result<Vec<Product>, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    product_repository::list_products(&connection, search)
}

#[tauri::command]
pub fn create_product(state: State<'_, AppState>, input: ProductInput) -> Result<Product, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    product_repository::create_product(&connection, input)
}

#[tauri::command]
pub fn update_product(
    state: State<'_, AppState>,
    id: i64,
    input: ProductInput,
) -> Result<Product, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    product_repository::update_product(&connection, id, input)
}

#[tauri::command]
pub fn deactivate_product(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    product_repository::deactivate_product(&connection, id)
}
