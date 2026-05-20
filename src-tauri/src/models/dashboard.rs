use crate::models::{product::Product, sale::Sale};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopProduct {
    pub product_id: i64,
    pub name: String,
    pub quantity_sold: i64,
    pub revenue: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardMetrics {
    pub today_sales_count: i64,
    pub today_revenue: f64,
    pub product_count: i64,
    pub low_stock_count: i64,
    pub top_products: Vec<TopProduct>,
    pub recent_sales: Vec<Sale>,
    pub low_stock_products: Vec<Product>,
}
