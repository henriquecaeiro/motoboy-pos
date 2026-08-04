import type { Product } from "./domain";

export interface MotoStockSettings {
  api_base_url: string;
  api_timeout_seconds: number;
}

export interface MotoStockHealth {
  status: string;
  project?: string | null;
  model_loaded: boolean;
}

export interface MotoStockAssistantHealth {
  status: string;
  ollama_available: boolean;
  model: string;
  model_available: boolean;
}

export interface MotoStockConnectionStatus {
  api: MotoStockHealth | null;
  assistant: MotoStockAssistantHealth | null;
  api_error: string | null;
  assistant_error: string | null;
}

export interface MotoStockProductCatalog {
  count: number;
  products: string[];
}

export interface MotoStockProductMapping {
  local_product_id: number;
  local_product_name: string;
  local_sku: string;
  category: string;
  motostock_product_name: string;
  supplier_lead_time_days: number;
  created_at: string;
  updated_at: string;
}

export interface MotoStockSyncStatus {
  pending_sales: number;
  pending_inventory_snapshots: number;
  blocked: number;
  failed: number;
  synced: number;
  last_sync_at: string | null;
  last_error: string | null;
}

export interface MotoStockSyncResult {
  attempted: number;
  synced: number;
  failed: number;
  blocked: number;
  errors: string[];
}

export interface MotoStockBackfillResult {
  created: number;
  blocked: number;
  skipped: number;
}

export interface MotoStockRecommendation {
  product_name: string;
  forecast_horizon_days: number;
  forecasted_demand_raw: number;
  forecasted_demand_non_negative: number;
  forecasted_demand_units: number;
  current_stock: number;
  safety_stock: number;
  required_stock: number;
  recommended_purchase_quantity: number;
  supplier_lead_time_days: number;
  stock_status: "critical" | "warning" | "healthy" | "overstock";
  priority_score: number;
}

export interface MotoStockRecommendationsResponse {
  generated_at: string;
  selected_model: string;
  horizon_days: number;
  count: number;
  recommendations: MotoStockRecommendation[];
}

export interface MotoStockRefreshResponse {
  status: string;
  run_key: string;
  selected_model: string;
  horizon_days: number;
  features_rows: number;
  recommendations_count: number;
  last_historical_date: string;
  started_at: string;
  finished_at: string;
}

export interface MotoStockRecommendationSummary {
  selected_model: string;
  forecast_horizon_days: number;
  total_products: number;
  critical_products: number;
  warning_products: number;
  healthy_products: number;
  overstock_products: number;
  total_recommended_purchase_units: number;
  highest_priority_product: string | null;
}

export interface MotoStockForecastItem {
  date: string;
  forecast_raw: number;
  forecast_non_negative: number;
}

export interface MotoStockPrediction {
  product_name: string;
  forecast_start_date: string;
  forecast_end_date: string;
  horizon_days: number;
  forecasted_demand_raw: number;
  forecasted_demand_units: number;
  daily_forecast: MotoStockForecastItem[];
}

export interface MotoStockAssistantSource {
  source: string;
  section: string;
  chunk_id: string;
  score: number;
}

export interface MotoStockAssistantResponse {
  answer: string;
  model: string;
  tools_used: string[];
  sources: MotoStockAssistantSource[];
}

export type MotoStockUnmappedProduct = Product;
