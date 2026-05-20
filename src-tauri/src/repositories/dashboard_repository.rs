use crate::models::{
    dashboard::{DashboardMetrics, TopProduct},
    product::Product,
};
use crate::repositories::sale_repository::list_recent_sales;
use chrono::Utc;
use rusqlite::{params, Connection, Row};

fn map_product(row: &Row<'_>) -> rusqlite::Result<Product> {
    Ok(Product {
        id: row.get(0)?,
        name: row.get(1)?,
        sku: row.get(2)?,
        category: row.get(3)?,
        description: row.get(4)?,
        cost_price: row.get(5)?,
        sale_price: row.get(6)?,
        stock_quantity: row.get(7)?,
        minimum_stock: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
        active: row.get::<_, i64>(11)? == 1,
    })
}

pub fn get_dashboard_metrics(connection: &Connection) -> Result<DashboardMetrics, String> {
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let today_sales_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sales WHERE substr(created_at, 1, 10) = ?1",
            params![today],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    let today_revenue: f64 = connection
        .query_row(
            "SELECT COALESCE(SUM(total), 0) FROM sales WHERE substr(created_at, 1, 10) = ?1",
            params![today],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    let product_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM products WHERE active = 1",
            [],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    let low_stock_count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM products WHERE active = 1 AND stock_quantity <= minimum_stock",
            [],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    let mut top_statement = connection
        .prepare(
            "
            SELECT si.product_id, si.product_name_snapshot, SUM(si.quantity), SUM(si.total_price)
            FROM sale_items si
            INNER JOIN sales s ON s.id = si.sale_id
            GROUP BY si.product_id, si.product_name_snapshot
            ORDER BY SUM(si.quantity) DESC
            LIMIT 5
            ",
        )
        .map_err(|error| error.to_string())?;
    let top_rows = top_statement
        .query_map([], |row| {
            Ok(TopProduct {
                product_id: row.get(0)?,
                name: row.get(1)?,
                quantity_sold: row.get(2)?,
                revenue: row.get(3)?,
            })
        })
        .map_err(|error| error.to_string())?;

    let mut top_products = Vec::new();
    for row in top_rows {
        top_products.push(row.map_err(|error| error.to_string())?);
    }

    let mut low_stock_statement = connection
        .prepare(
            "
            SELECT id, name, sku, category, description, cost_price, sale_price,
                   stock_quantity, minimum_stock, created_at, updated_at, active
            FROM products
            WHERE active = 1 AND stock_quantity <= minimum_stock
            ORDER BY stock_quantity ASC, name ASC
            LIMIT 8
            ",
        )
        .map_err(|error| error.to_string())?;
    let low_stock_rows = low_stock_statement
        .query_map([], map_product)
        .map_err(|error| error.to_string())?;

    let mut low_stock_products = Vec::new();
    for row in low_stock_rows {
        low_stock_products.push(row.map_err(|error| error.to_string())?);
    }

    Ok(DashboardMetrics {
        today_sales_count,
        today_revenue,
        product_count,
        low_stock_count,
        top_products,
        recent_sales: list_recent_sales(connection, 6)?,
        low_stock_products,
    })
}
