use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub sku: String,
    pub category: String,
    pub description: String,
    pub cost_price: f64,
    pub sale_price: f64,
    pub stock_quantity: i64,
    pub minimum_stock: i64,
    pub created_at: String,
    pub updated_at: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductInput {
    pub name: String,
    pub sku: String,
    pub category: String,
    pub description: String,
    pub cost_price: f64,
    pub sale_price: f64,
    pub stock_quantity: i64,
    pub minimum_stock: i64,
    pub active: bool,
}
