import { invoke } from "@tauri-apps/api/core";
import type {
  DashboardMetrics,
  Product,
  ProductInput,
  SaleReceipt,
  PaymentMethod,
  StockMovement
} from "../types/domain";
import type {
  MotoStockAssistantResponse,
  MotoStockBackfillResult,
  MotoStockConnectionStatus,
  MotoStockPrediction,
  MotoStockProductCatalog,
  MotoStockProductMapping,
  MotoStockRecommendationSummary,
  MotoStockRecommendationsResponse,
  MotoStockRefreshResponse,
  MotoStockSettings,
  MotoStockSyncResult,
  MotoStockSyncStatus,
  MotoStockUnmappedProduct
} from "../types/motostock";

export const api = {
  listProducts: (search?: string) =>
    invoke<Product[]>("list_products", { search: search || null }),

  createProduct: (input: ProductInput) =>
    invoke<Product>("create_product", { input }),

  updateProduct: (id: number, input: ProductInput) =>
    invoke<Product>("update_product", { id, input }),

  deactivateProduct: (id: number) =>
    invoke<void>("deactivate_product", { id }),

  searchSaleProducts: (search?: string) =>
    invoke<Product[]>("search_sale_products", { search: search || null }),

  createSale: (input: {
    items: Array<{ product_id: number; quantity: number }>;
    discount: number;
    payment_method: PaymentMethod;
  }) => invoke<SaleReceipt>("create_sale", { input }),

  listStock: (search?: string) =>
    invoke<Product[]>("list_stock", { search: search || null }),

  adjustStock: (input: { product_id: number; new_quantity: number; reason: string }) =>
    invoke<StockMovement>("adjust_stock", { input }),

  listStockMovements: (productId?: number) =>
    invoke<StockMovement[]>("list_stock_movements", { productId: productId || null }),

  getDashboardMetrics: () => invoke<DashboardMetrics>("get_dashboard_metrics"),

  getMotoStockSettings: () => invoke<MotoStockSettings>("get_motostock_settings"),

  updateMotoStockSettings: (input: MotoStockSettings) =>
    invoke<MotoStockSettings>("update_motostock_settings", { input }),

  checkMotoStockConnection: () =>
    invoke<MotoStockConnectionStatus>("check_motostock_connection"),

  getMotoStockCatalog: () =>
    invoke<MotoStockProductCatalog>("get_motostock_catalog"),

  getMotoStockProductMappings: () =>
    invoke<MotoStockProductMapping[]>("get_motostock_product_mappings"),

  getMotoStockUnmappedProducts: () =>
    invoke<MotoStockUnmappedProduct[]>("get_motostock_unmapped_products"),

  saveMotoStockProductMapping: (input: {
    local_product_id: number;
    motostock_product_name: string;
    supplier_lead_time_days: number;
  }) => invoke<MotoStockProductMapping>("save_motostock_product_mapping", { input }),

  deleteMotoStockProductMapping: (localProductId: number) =>
    invoke<void>("delete_motostock_product_mapping", { localProductId }),

  getMotoStockSyncStatus: () =>
    invoke<MotoStockSyncStatus>("get_motostock_sync_status"),

  syncMotoStockPending: () =>
    invoke<MotoStockSyncResult>("sync_motostock_pending"),

  retryMotoStockFailed: () =>
    invoke<MotoStockSyncResult>("retry_motostock_failed"),

  backfillMotoStockHistory: () =>
    invoke<MotoStockBackfillResult>("backfill_motostock_history"),

  queueCurrentInventorySnapshots: () =>
    invoke<MotoStockBackfillResult>("queue_current_inventory_snapshots"),

  getMotoStockRecommendations: (horizonDays?: number) =>
    invoke<MotoStockRecommendationsResponse | null>("get_motostock_recommendations", {
      horizonDays: horizonDays ?? null
    }),

  refreshMotoStockRecommendations: (horizonDays: number) =>
    invoke<MotoStockRefreshResponse>("refresh_motostock_recommendations", { horizonDays }),

  getMotoStockRecommendationSummary: (horizonDays: number) =>
    invoke<MotoStockRecommendationSummary>("get_motostock_recommendation_summary", { horizonDays }),

  predictMotoStockDemand: (input: { local_product_id: number; horizon_days: number }) =>
    invoke<MotoStockPrediction>("predict_motostock_demand", { input }),

  askMotoStockAssistant: (message: string) =>
    invoke<MotoStockAssistantResponse>("ask_motostock_assistant", { message })
};
