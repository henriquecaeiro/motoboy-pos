use crate::models::{
    product::Product,
    stock::{StockAdjustmentInput, StockMovement},
};
use crate::repositories::motostock_repository;
use chrono::Utc;
use rusqlite::{params, Connection, Row};

fn map_stock_movement(row: &Row<'_>) -> rusqlite::Result<StockMovement> {
    Ok(StockMovement {
        id: row.get(0)?,
        product_id: row.get(1)?,
        product_name: row.get(2)?,
        sku: row.get(3)?,
        movement_type: row.get(4)?,
        quantity: row.get(5)?,
        previous_quantity: row.get(6)?,
        new_quantity: row.get(7)?,
        reason: row.get(8)?,
        created_at: row.get(9)?,
    })
}

pub fn list_stock(connection: &Connection, search: Option<String>) -> Result<Vec<Product>, String> {
    crate::repositories::product_repository::list_products(connection, search)
}

pub fn adjust_stock(
    connection: &mut Connection,
    input: StockAdjustmentInput,
) -> Result<StockMovement, String> {
    if input.new_quantity < 0 {
        return Err("New stock quantity cannot be negative.".into());
    }
    if input.reason.trim().is_empty() {
        return Err("Adjustment reason is required.".into());
    }

    let transaction = connection
        .transaction()
        .map_err(|error| error.to_string())?;
    let (previous_quantity,): (i64,) = transaction
        .query_row(
            "SELECT stock_quantity FROM products WHERE id = ?1",
            params![input.product_id],
            |row| Ok((row.get(0)?,)),
        )
        .map_err(|_| "Product not found.".to_string())?;

    let now = Utc::now().to_rfc3339();
    let difference = (input.new_quantity - previous_quantity).abs();
    transaction
        .execute(
            "
            UPDATE products
            SET stock_quantity = ?1, updated_at = ?2
            WHERE id = ?3
            ",
            params![input.new_quantity, now, input.product_id],
        )
        .map_err(|error| error.to_string())?;

    transaction
        .execute(
            "
            INSERT INTO stock_movements (
                product_id, type, quantity, previous_quantity, new_quantity, reason, created_at
            )
            VALUES (?1, 'ADJUSTMENT', ?2, ?3, ?4, ?5, ?6)
            ",
            params![
                input.product_id,
                difference,
                previous_quantity,
                input.new_quantity,
                input.reason.trim(),
                now
            ],
        )
        .map_err(|error| error.to_string())?;

    let movement_id = transaction.last_insert_rowid();
    motostock_repository::queue_inventory_snapshot_event(
        &transaction,
        &format!("motoboy-pos:stock-movement:{movement_id}"),
        input.product_id,
        input.new_quantity,
        &now,
    )?;
    transaction.commit().map_err(|error| error.to_string())?;
    get_stock_movement_by_id(connection, movement_id)
}

pub fn list_stock_movements(
    connection: &Connection,
    product_id: Option<i64>,
) -> Result<Vec<StockMovement>, String> {
    let mut movements = Vec::new();

    if let Some(product_id) = product_id {
        let mut statement = connection
            .prepare(
                "
                SELECT sm.id, sm.product_id, p.name, p.sku, sm.type, sm.quantity,
                       sm.previous_quantity, sm.new_quantity, sm.reason, sm.created_at
                FROM stock_movements sm
                INNER JOIN products p ON p.id = sm.product_id
                WHERE sm.product_id = ?1
                ORDER BY sm.created_at DESC
                LIMIT 100
                ",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map(params![product_id], map_stock_movement)
            .map_err(|error| error.to_string())?;
        for row in rows {
            movements.push(row.map_err(|error| error.to_string())?);
        }
    } else {
        let mut statement = connection
            .prepare(
                "
                SELECT sm.id, sm.product_id, p.name, p.sku, sm.type, sm.quantity,
                       sm.previous_quantity, sm.new_quantity, sm.reason, sm.created_at
                FROM stock_movements sm
                INNER JOIN products p ON p.id = sm.product_id
                ORDER BY sm.created_at DESC
                LIMIT 100
                ",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([], map_stock_movement)
            .map_err(|error| error.to_string())?;
        for row in rows {
            movements.push(row.map_err(|error| error.to_string())?);
        }
    }

    Ok(movements)
}

fn get_stock_movement_by_id(
    connection: &Connection,
    movement_id: i64,
) -> Result<StockMovement, String> {
    connection
        .query_row(
            "
            SELECT sm.id, sm.product_id, p.name, p.sku, sm.type, sm.quantity,
                   sm.previous_quantity, sm.new_quantity, sm.reason, sm.created_at
            FROM stock_movements sm
            INNER JOIN products p ON p.id = sm.product_id
            WHERE sm.id = ?1
            ",
            params![movement_id],
            map_stock_movement,
        )
        .map_err(|error| error.to_string())
}
