use crate::{models::dashboard::DashboardMetrics, repositories::dashboard_repository, AppState};
use tauri::State;

#[tauri::command]
pub fn get_dashboard_metrics(state: State<'_, AppState>) -> Result<DashboardMetrics, String> {
    let connection = state.db.lock().map_err(|error| error.to_string())?;
    dashboard_repository::get_dashboard_metrics(&connection)
}
