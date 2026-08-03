use crate::models::sale::{Sale, SaleInput, SaleItem, SaleReceipt};
use crate::repositories::motostock_repository;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension, Row};

struct ProductForSale {
    id: i64,
    name: String,
    sale_price: f64,
    stock_quantity: i64,
    active: bool,
}

fn map_sale(row: &Row<'_>) -> rusqlite::Result<Sale> {
    Ok(Sale {
        id: row.get(0)?,
        sale_number: row.get(1)?,
        subtotal: row.get(2)?,
        discount: row.get(3)?,
        total: row.get(4)?,
        payment_method: row.get(5)?,
        created_at: row.get(6)?,
    })
}

fn map_sale_item(row: &Row<'_>) -> rusqlite::Result<SaleItem> {
    Ok(SaleItem {
        id: row.get(0)?,
        sale_id: row.get(1)?,
        product_id: row.get(2)?,
        product_name_snapshot: row.get(3)?,
        quantity: row.get(4)?,
        unit_price: row.get(5)?,
        total_price: row.get(6)?,
    })
}

fn validate_payment_method(payment_method: &str) -> Result<(), String> {
    match payment_method {
        "CASH" | "CREDIT_CARD" | "DEBIT_CARD" | "PIX" => Ok(()),
        _ => Err("Invalid payment method.".into()),
    }
}

fn next_sale_number(connection: &Connection, date_key: &str) -> Result<String, String> {
    let prefix = format!("SD-{}-", date_key);
    let like_term = format!("{}%", prefix);
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sales WHERE sale_number LIKE ?1",
            params![like_term],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    Ok(format!("{}{:04}", prefix, count + 1))
}

pub fn create_sale(connection: &mut Connection, input: SaleInput) -> Result<SaleReceipt, String> {
    if input.items.is_empty() {
        return Err("Sale must have at least one item.".into());
    }
    if input.discount < 0.0 {
        return Err("Discount cannot be negative.".into());
    }
    validate_payment_method(&input.payment_method)?;

    let transaction = connection
        .transaction()
        .map_err(|error| error.to_string())?;
    let now = Utc::now();
    let now_string = now.to_rfc3339();
    let sale_number = next_sale_number(&transaction, &now.format("%Y%m%d").to_string())?;

    let mut subtotal = 0.0;
    let mut sale_products = Vec::new();

    for item in &input.items {
        if item.quantity <= 0 {
            return Err("Item quantity must be greater than zero.".into());
        }

        let product = transaction
            .query_row(
                "
                SELECT id, name, sale_price, stock_quantity, active
                FROM products
                WHERE id = ?1
                ",
                params![item.product_id],
                |row| {
                    Ok(ProductForSale {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        sale_price: row.get(2)?,
                        stock_quantity: row.get(3)?,
                        active: row.get::<_, i64>(4)? == 1,
                    })
                },
            )
            .optional()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "Product not found.".to_string())?;

        if !product.active {
            return Err(format!("Product '{}' is inactive.", product.name));
        }
        if item.quantity > product.stock_quantity {
            return Err(format!(
                "Insufficient stock for '{}'. Available: {}.",
                product.name, product.stock_quantity
            ));
        }

        subtotal += product.sale_price * item.quantity as f64;
        sale_products.push((item.quantity, product));
    }

    if input.discount > subtotal {
        return Err("Discount cannot be greater than subtotal.".into());
    }

    let total = subtotal - input.discount;
    transaction
        .execute(
            "
            INSERT INTO sales (sale_number, subtotal, discount, total, payment_method, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ",
            params![
                sale_number,
                subtotal,
                input.discount,
                total,
                input.payment_method,
                now_string
            ],
        )
        .map_err(|error| error.to_string())?;

    let sale_id = transaction.last_insert_rowid();

    for (quantity, product) in sale_products {
        let item_total = product.sale_price * quantity as f64;
        let new_quantity = product.stock_quantity - quantity;

        transaction
            .execute(
                "
                INSERT INTO sale_items (
                    sale_id, product_id, product_name_snapshot, quantity, unit_price, total_price
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ",
                params![
                    sale_id,
                    product.id,
                    product.name,
                    quantity,
                    product.sale_price,
                    item_total
                ],
            )
            .map_err(|error| error.to_string())?;

        let sale_item_id = transaction.last_insert_rowid();

        transaction
            .execute(
                "
                UPDATE products
                SET stock_quantity = ?1, updated_at = ?2
                WHERE id = ?3
                ",
                params![new_quantity, now_string, product.id],
            )
            .map_err(|error| error.to_string())?;

        transaction
            .execute(
                "
                INSERT INTO stock_movements (
                    product_id, type, quantity, previous_quantity, new_quantity, reason, created_at
                )
                VALUES (?1, 'SALE', ?2, ?3, ?4, ?5, ?6)
                ",
                params![
                    product.id,
                    quantity,
                    product.stock_quantity,
                    new_quantity,
                    format!("Sale {}", sale_number),
                    now_string
                ],
            )
            .map_err(|error| error.to_string())?;

        let discount_pct = if subtotal > 0.0 {
            input.discount / subtotal * 100.0
        } else {
            0.0
        };
        let net_revenue = if subtotal > 0.0 {
            (item_total - (input.discount * item_total / subtotal)).max(0.0)
        } else {
            item_total
        };
        // The POS commits the sale and its outbox event together.  FastAPI is
        // consulted only by a later sync command, so AI availability cannot
        // reject or undo a local sale.
        motostock_repository::queue_sale_item_event(
            &transaction,
            motostock_repository::SaleEventInput {
                sale_item_id,
                product_id: product.id,
                sale_date: &now.format("%Y-%m-%d").to_string(),
                quantity_sold: quantity,
                unit_price_brl: product.sale_price,
                total_revenue_brl: net_revenue,
                discount_pct,
                current_stock_snapshot: Some(new_quantity),
            },
        )?;
    }

    transaction.commit().map_err(|error| error.to_string())?;
    get_sale_receipt(connection, sale_id)
}

pub fn get_sale_receipt(connection: &Connection, sale_id: i64) -> Result<SaleReceipt, String> {
    let sale = connection
        .query_row(
            "
            SELECT id, sale_number, subtotal, discount, total, payment_method, created_at
            FROM sales
            WHERE id = ?1
            ",
            params![sale_id],
            map_sale,
        )
        .map_err(|error| error.to_string())?;

    let mut statement = connection
        .prepare(
            "
            SELECT id, sale_id, product_id, product_name_snapshot, quantity, unit_price, total_price
            FROM sale_items
            WHERE sale_id = ?1
            ORDER BY id ASC
            ",
        )
        .map_err(|error| error.to_string())?;

    let rows = statement
        .query_map(params![sale_id], map_sale_item)
        .map_err(|error| error.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|error| error.to_string())?);
    }

    Ok(SaleReceipt { sale, items })
}

pub fn list_recent_sales(connection: &Connection, limit: i64) -> Result<Vec<Sale>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT id, sale_number, subtotal, discount, total, payment_method, created_at
            FROM sales
            ORDER BY created_at DESC
            LIMIT ?1
            ",
        )
        .map_err(|error| error.to_string())?;

    let rows = statement
        .query_map(params![limit], map_sale)
        .map_err(|error| error.to_string())?;

    let mut sales = Vec::new();
    for row in rows {
        sales.push(row.map_err(|error| error.to_string())?);
    }

    Ok(sales)
}
