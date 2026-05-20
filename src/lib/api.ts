import { invoke } from "@tauri-apps/api/core";
import type {
  DashboardMetrics,
  Product,
  ProductInput,
  SaleReceipt,
  PaymentMethod,
  StockMovement
} from "../types/domain";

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

  getDashboardMetrics: () => invoke<DashboardMetrics>("get_dashboard_metrics")
};
