export type PaymentMethod = "CASH" | "CREDIT_CARD" | "DEBIT_CARD" | "PIX";

export interface Product {
  id: number;
  name: string;
  sku: string;
  category: string;
  description: string;
  cost_price: number;
  sale_price: number;
  stock_quantity: number;
  minimum_stock: number;
  created_at: string;
  updated_at: string;
  active: boolean;
}

export type ProductInput = Omit<Product, "id" | "created_at" | "updated_at">;

export interface Sale {
  id: number;
  sale_number: string;
  subtotal: number;
  discount: number;
  total: number;
  payment_method: PaymentMethod;
  created_at: string;
}

export interface SaleItem {
  id: number;
  sale_id: number;
  product_id: number;
  product_name_snapshot: string;
  quantity: number;
  unit_price: number;
  total_price: number;
}

export interface SaleReceipt {
  sale: Sale;
  items: SaleItem[];
}

export interface StockMovement {
  id: number;
  product_id: number;
  product_name: string;
  sku: string;
  movement_type: "IN" | "OUT" | "ADJUSTMENT" | "SALE";
  quantity: number;
  previous_quantity: number;
  new_quantity: number;
  reason: string;
  created_at: string;
}

export interface TopProduct {
  product_id: number;
  name: string;
  quantity_sold: number;
  revenue: number;
}

export interface DashboardMetrics {
  today_sales_count: number;
  today_revenue: number;
  product_count: number;
  low_stock_count: number;
  top_products: TopProduct[];
  recent_sales: Sale[];
  low_stock_products: Product[];
}
