use serde::{Deserialize, Serialize};

use crate::integrations::motostock::models::{ApiHealth, AssistantHealth};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotoStockSettings {
    pub api_base_url: String,
    pub api_timeout_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MotoStockSettingsInput {
    pub api_base_url: String,
    pub api_timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MotoStockConnectionStatus {
    pub api: Option<ApiHealth>,
    pub assistant: Option<AssistantHealth>,
    pub api_error: Option<String>,
    pub assistant_error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MotoStockForecastInput {
    pub local_product_id: i64,
    pub horizon_days: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotoStockProductMapping {
    pub local_product_id: i64,
    pub local_product_name: String,
    pub local_sku: String,
    pub category: String,
    pub motostock_product_name: String,
    pub supplier_lead_time_days: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MotoStockProductMappingInput {
    pub local_product_id: i64,
    pub motostock_product_name: String,
    pub supplier_lead_time_days: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MotoStockSyncStatus {
    pub pending_sales: i64,
    pub pending_inventory_snapshots: i64,
    pub blocked: i64,
    pub failed: i64,
    pub synced: i64,
    pub last_sync_at: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MotoStockSyncResult {
    pub attempted: i64,
    pub synced: i64,
    pub failed: i64,
    pub blocked: i64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MotoStockOutboxEvent {
    pub id: i64,
    pub event_type: String,
    pub local_product_id: Option<i64>,
    pub payload_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MotoStockBackfillResult {
    pub created: i64,
    pub blocked: i64,
    pub skipped: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleOutboxPayload {
    pub local_product_id: i64,
    pub sale_item_id: i64,
    pub sale_date: String,
    pub quantity_sold: i64,
    pub unit_price_brl: f64,
    pub total_revenue_brl: f64,
    pub discount_pct: f64,
    pub current_stock_snapshot: Option<i64>,
    pub supplier_lead_time_days: Option<i64>,
    pub product_name: Option<String>,
    pub external_id: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryOutboxPayload {
    pub local_product_id: i64,
    pub quantity_on_hand: i64,
    pub supplier_lead_time_days: Option<i64>,
    pub observed_at: String,
    pub product_name: Option<String>,
    pub external_id: String,
    pub idempotency_key: String,
}
