use crate::models::product::{Product, ProductInput};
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

fn validate_product(input: &ProductInput) -> Result<(), String> {
    if input.name.trim().is_empty() {
        return Err("Product name is required.".into());
    }
    if input.sku.trim().is_empty() {
        return Err("Product SKU is required.".into());
    }
    if input.category.trim().is_empty() {
        return Err("Product category is required.".into());
    }
    if input.sale_price <= 0.0 {
        return Err("Sale price must be greater than zero.".into());
    }
    if input.cost_price < 0.0 {
        return Err("Cost price cannot be negative.".into());
    }
    if input.stock_quantity < 0 {
        return Err("Stock cannot be negative.".into());
    }
    if input.minimum_stock < 0 {
        return Err("Minimum stock cannot be negative.".into());
    }

    Ok(())
}

pub fn list_products(connection: &Connection, search: Option<String>) -> Result<Vec<Product>, String> {
    let mut products = Vec::new();
    let search_term = search.unwrap_or_default();

    if search_term.trim().is_empty() {
        let mut statement = connection
            .prepare(
                "
                SELECT id, name, sku, category, description, cost_price, sale_price,
                       stock_quantity, minimum_stock, created_at, updated_at, active
                FROM products
                ORDER BY active DESC, name ASC
                ",
            )
            .map_err(|error| error.to_string())?;

        let rows = statement
            .query_map([], map_product)
            .map_err(|error| error.to_string())?;

        for row in rows {
            products.push(row.map_err(|error| error.to_string())?);
        }
    } else {
        let like_term = format!("%{}%", search_term.trim());
        let mut statement = connection
            .prepare(
                "
                SELECT id, name, sku, category, description, cost_price, sale_price,
                       stock_quantity, minimum_stock, created_at, updated_at, active
                FROM products
                WHERE name LIKE ?1 OR sku LIKE ?1 OR category LIKE ?1
                ORDER BY active DESC, name ASC
                ",
            )
            .map_err(|error| error.to_string())?;

        let rows = statement
            .query_map(params![like_term], map_product)
            .map_err(|error| error.to_string())?;

        for row in rows {
            products.push(row.map_err(|error| error.to_string())?);
        }
    }

    Ok(products)
}

pub fn create_product(connection: &Connection, input: ProductInput) -> Result<Product, String> {
    validate_product(&input)?;

    let now = Utc::now().to_rfc3339();
    connection
        .execute(
            "
            INSERT INTO products (
                name, sku, category, description, cost_price, sale_price,
                stock_quantity, minimum_stock, created_at, updated_at, active
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, ?10)
            ",
            params![
                input.name.trim(),
                input.sku.trim(),
                input.category.trim(),
                input.description.trim(),
                input.cost_price,
                input.sale_price,
                input.stock_quantity,
                input.minimum_stock,
                now,
                if input.active { 1 } else { 0 }
            ],
        )
        .map_err(|error| error.to_string())?;

    let product_id = connection.last_insert_rowid();
    if input.stock_quantity > 0 {
        // Records opening stock as an inventory movement for audit history.
        connection
            .execute(
                "
                INSERT INTO stock_movements (
                    product_id, type, quantity, previous_quantity, new_quantity, reason, created_at
                )
                VALUES (?1, 'IN', ?2, 0, ?2, 'Product registration opening stock', ?3)
                ",
                params![product_id, input.stock_quantity, now],
            )
            .map_err(|error| error.to_string())?;
    }

    get_product_by_id(connection, product_id)
}

pub fn update_product(
    connection: &Connection,
    product_id: i64,
    input: ProductInput,
) -> Result<Product, String> {
    validate_product(&input)?;

    let now = Utc::now().to_rfc3339();
    let affected_rows = connection
        .execute(
            "
            UPDATE products
            SET name = ?1,
                sku = ?2,
                category = ?3,
                description = ?4,
                cost_price = ?5,
                sale_price = ?6,
                stock_quantity = ?7,
                minimum_stock = ?8,
                updated_at = ?9,
                active = ?10
            WHERE id = ?11
            ",
            params![
                input.name.trim(),
                input.sku.trim(),
                input.category.trim(),
                input.description.trim(),
                input.cost_price,
                input.sale_price,
                input.stock_quantity,
                input.minimum_stock,
                now,
                if input.active { 1 } else { 0 },
                product_id
            ],
        )
        .map_err(|error| error.to_string())?;

    if affected_rows == 0 {
        return Err("Product not found.".into());
    }

    get_product_by_id(connection, product_id)
}

pub fn deactivate_product(connection: &Connection, product_id: i64) -> Result<(), String> {
    let now = Utc::now().to_rfc3339();
    let affected_rows = connection
        .execute(
            "UPDATE products SET active = 0, updated_at = ?1 WHERE id = ?2",
            params![now, product_id],
        )
        .map_err(|error| error.to_string())?;

    if affected_rows == 0 {
        return Err("Product not found.".into());
    }

    Ok(())
}

pub fn get_product_by_id(connection: &Connection, product_id: i64) -> Result<Product, String> {
    connection
        .query_row(
            "
            SELECT id, name, sku, category, description, cost_price, sale_price,
                   stock_quantity, minimum_stock, created_at, updated_at, active
            FROM products
            WHERE id = ?1
            ",
            params![product_id],
            map_product,
        )
        .map_err(|error| error.to_string())
}

pub fn search_active_products(
    connection: &Connection,
    search: Option<String>,
) -> Result<Vec<Product>, String> {
    let search_term = search.unwrap_or_default();
    let like_term = format!("%{}%", search_term.trim());
    let mut products = Vec::new();
    let mut statement = connection
        .prepare(
            "
            SELECT id, name, sku, category, description, cost_price, sale_price,
                   stock_quantity, minimum_stock, created_at, updated_at, active
            FROM products
            WHERE active = 1
              AND (?1 = '%%' OR name LIKE ?1 OR sku LIKE ?1 OR category LIKE ?1)
            ORDER BY name ASC
            LIMIT 50
            ",
        )
        .map_err(|error| error.to_string())?;

    let rows = statement
        .query_map(params![like_term], map_product)
        .map_err(|error| error.to_string())?;

    for row in rows {
        products.push(row.map_err(|error| error.to_string())?);
    }

    Ok(products)
}
