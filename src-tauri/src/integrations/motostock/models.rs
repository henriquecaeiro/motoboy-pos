use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiHealth {
    pub status: String,
    pub project: Option<String>,
    pub model_loaded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantHealth {
    pub status: String,
    pub ollama_available: bool,
    pub model: String,
    pub model_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotoStockProductCatalog {
    pub count: usize,
    pub products: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleItemRequest {
    pub product_name: String,
    pub sale_date: String,
    pub quantity_sold: i64,
    pub unit_price_brl: f64,
    pub total_revenue_brl: f64,
    pub discount_pct: f64,
    pub current_stock_snapshot: Option<i64>,
    pub supplier_lead_time_days: i64,
    pub external_id: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleBatchRequest {
    pub sales: Vec<SaleItemRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleBatchResponse {
    pub message: String,
    pub inserted: i64,
    pub skipped: i64,
    pub sale_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventorySnapshotRequest {
    pub product_name: String,
    pub quantity_on_hand: i64,
    pub supplier_lead_time_days: i64,
    pub observed_at: String,
    pub external_id: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventorySnapshotBatchRequest {
    pub snapshots: Vec<InventorySnapshotRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventorySnapshotBatchResponse {
    pub message: String,
    pub inserted: i64,
    pub skipped: i64,
    pub updated: i64,
    pub snapshot_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionRequest {
    pub product_name: String,
    pub horizon_days: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyForecastItem {
    pub date: String,
    pub forecast_raw: f64,
    pub forecast_non_negative: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionResponse {
    pub product_name: String,
    pub forecast_start_date: String,
    pub forecast_end_date: String,
    pub horizon_days: i64,
    pub forecasted_demand_raw: f64,
    pub forecasted_demand_units: i64,
    pub daily_forecast: Vec<DailyForecastItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationItem {
    pub product_name: String,
    pub forecast_horizon_days: i64,
    pub forecasted_demand_raw: f64,
    pub forecasted_demand_non_negative: f64,
    pub forecasted_demand_units: i64,
    pub current_stock: i64,
    pub safety_stock: i64,
    pub required_stock: i64,
    pub recommended_purchase_quantity: i64,
    pub supplier_lead_time_days: i64,
    pub stock_status: String,
    pub priority_score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationsResponse {
    pub generated_at: String,
    pub selected_model: String,
    pub horizon_days: i64,
    pub count: i64,
    pub recommendations: Vec<RecommendationItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationsSummary {
    pub selected_model: String,
    pub forecast_horizon_days: i64,
    pub total_products: i64,
    pub critical_products: i64,
    pub warning_products: i64,
    pub healthy_products: i64,
    pub overstock_products: i64,
    pub total_recommended_purchase_units: i64,
    pub highest_priority_product: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshRequest {
    pub horizon_days: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshResponse {
    pub status: String,
    pub run_key: String,
    pub selected_model: String,
    pub horizon_days: i64,
    pub features_rows: i64,
    pub recommendations_count: i64,
    pub last_historical_date: String,
    pub started_at: String,
    pub finished_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantRequest {
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantSource {
    pub source: String,
    pub section: String,
    pub chunk_id: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantResponse {
    pub answer: String,
    pub model: String,
    #[serde(default)]
    pub tools_used: Vec<String>,
    #[serde(default)]
    pub sources: Vec<AssistantSource>,
}

#[derive(Debug, Deserialize)]
struct ErrorBody {
    detail: Option<String>,
}

pub(crate) fn error_detail(body: &str) -> Option<String> {
    serde_json::from_str::<ErrorBody>(body)
        .ok()
        .and_then(|error| error.detail)
}
