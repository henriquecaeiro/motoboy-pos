use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use serde_json::to_string;
use std::env;

use crate::integrations::motostock::client::{DEFAULT_API_BASE_URL, DEFAULT_API_TIMEOUT_SECONDS};
use crate::models::motostock::{
    InventoryOutboxPayload, MotoStockBackfillResult, MotoStockOutboxEvent, MotoStockProductMapping,
    MotoStockProductMappingInput, MotoStockSettings, MotoStockSyncStatus, SaleOutboxPayload,
};

fn now() -> String {
    Utc::now().to_rfc3339()
}

pub struct SaleEventInput<'a> {
    pub sale_item_id: i64,
    pub product_id: i64,
    pub sale_date: &'a str,
    pub quantity_sold: i64,
    pub unit_price_brl: f64,
    pub total_revenue_brl: f64,
    pub discount_pct: f64,
    pub current_stock_snapshot: Option<i64>,
}

type HistoricalSaleRow = (i64, i64, String, i64, f64, f64, f64, f64);

fn map_mapping(row: &Row<'_>) -> rusqlite::Result<MotoStockProductMapping> {
    Ok(MotoStockProductMapping {
        local_product_id: row.get(0)?,
        local_product_name: row.get(1)?,
        local_sku: row.get(2)?,
        category: row.get(3)?,
        motostock_product_name: row.get(4)?,
        supplier_lead_time_days: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

pub fn get_settings(connection: &Connection) -> Result<MotoStockSettings, String> {
    let row = connection
        .query_row(
            "SELECT api_base_url, api_timeout_seconds FROM motostock_settings WHERE id = 1",
            [],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
        )
        .optional()
        .map_err(|error| error.to_string())?;

    if let Some((api_base_url, api_timeout_seconds)) = row {
        return Ok(MotoStockSettings {
            api_base_url,
            api_timeout_seconds: api_timeout_seconds as u64,
        });
    }

    let api_base_url = env::var("MOTOSTOCK_API_BASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_API_BASE_URL.to_string());
    let api_timeout_seconds = env::var("MOTOSTOCK_API_TIMEOUT_SECONDS")
        .ok()
        .map(|value| {
            value
                .parse::<u64>()
                .map_err(|_| "MOTOSTOCK_API_TIMEOUT_SECONDS must be a number.".to_string())
        })
        .transpose()?
        .unwrap_or(DEFAULT_API_TIMEOUT_SECONDS);
    if !(1..=120).contains(&api_timeout_seconds) {
        return Err("MOTOSTOCK_API_TIMEOUT_SECONDS must be between 1 and 120.".into());
    }
    let timestamp = now();
    connection
        .execute(
            "
            INSERT INTO motostock_settings(
                id, api_base_url, api_timeout_seconds, created_at, updated_at
            ) VALUES (1, ?1, ?2, ?3, ?3)
            ",
            params![api_base_url, api_timeout_seconds as i64, timestamp],
        )
        .map_err(|error| error.to_string())?;

    Ok(MotoStockSettings {
        api_base_url,
        api_timeout_seconds,
    })
}

pub fn save_settings(
    connection: &Connection,
    settings: &MotoStockSettings,
) -> Result<MotoStockSettings, String> {
    let timestamp = now();
    connection
        .execute(
            "
            INSERT INTO motostock_settings(
                id, api_base_url, api_timeout_seconds, created_at, updated_at
            ) VALUES (1, ?1, ?2, ?3, ?3)
            ON CONFLICT(id) DO UPDATE SET
                api_base_url = excluded.api_base_url,
                api_timeout_seconds = excluded.api_timeout_seconds,
                updated_at = excluded.updated_at
            ",
            params![
                settings.api_base_url,
                settings.api_timeout_seconds as i64,
                timestamp
            ],
        )
        .map_err(|error| error.to_string())?;
    Ok(settings.clone())
}

pub fn list_mappings(connection: &Connection) -> Result<Vec<MotoStockProductMapping>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT p.id, p.name, p.sku, p.category, m.motostock_product_name,
                   m.supplier_lead_time_days, m.created_at, m.updated_at
            FROM motostock_product_mappings m
            INNER JOIN products p ON p.id = m.local_product_id
            ORDER BY p.name
            ",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], map_mapping)
        .map_err(|error| error.to_string())?;
    rows.map(|row| row.map_err(|error| error.to_string()))
        .collect()
}

pub fn list_unmapped_products(
    connection: &Connection,
) -> Result<Vec<crate::models::product::Product>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT p.id, p.name, p.sku, p.category, p.description, p.cost_price,
                   p.sale_price, p.stock_quantity, p.minimum_stock, p.created_at,
                   p.updated_at, p.active
            FROM products p
            LEFT JOIN motostock_product_mappings m ON m.local_product_id = p.id
            WHERE p.active = 1 AND m.local_product_id IS NULL
            ORDER BY p.name
            ",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], crate::repositories::product_repository::map_product)
        .map_err(|error| error.to_string())?;
    rows.map(|row| row.map_err(|error| error.to_string()))
        .collect()
}

pub fn get_mapping(
    connection: &Connection,
    local_product_id: i64,
) -> Result<Option<MotoStockProductMapping>, String> {
    connection
        .query_row(
            "
            SELECT p.id, p.name, p.sku, p.category, m.motostock_product_name,
                   m.supplier_lead_time_days, m.created_at, m.updated_at
            FROM motostock_product_mappings m
            INNER JOIN products p ON p.id = m.local_product_id
            WHERE p.id = ?1
            ",
            params![local_product_id],
            map_mapping,
        )
        .optional()
        .map_err(|error| error.to_string())
}

pub fn save_mapping(
    connection: &Connection,
    input: &MotoStockProductMappingInput,
) -> Result<MotoStockProductMapping, String> {
    if input.motostock_product_name.trim().is_empty() {
        return Err("MotoStock product name is required.".into());
    }
    if input.supplier_lead_time_days < 1 {
        return Err("Supplier lead time must be at least one day.".into());
    }
    let exists: Option<i64> = connection
        .query_row(
            "SELECT id FROM products WHERE id = ?1 AND active = 1",
            params![input.local_product_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    if exists.is_none() {
        return Err("Local product not found or inactive.".into());
    }

    let timestamp = now();
    connection
        .execute(
            "
            INSERT INTO motostock_product_mappings(
                local_product_id, motostock_product_name, supplier_lead_time_days,
                created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?4)
            ON CONFLICT(local_product_id) DO UPDATE SET
                motostock_product_name = excluded.motostock_product_name,
                supplier_lead_time_days = excluded.supplier_lead_time_days,
                updated_at = excluded.updated_at
            ",
            params![
                input.local_product_id,
                input.motostock_product_name.trim(),
                input.supplier_lead_time_days,
                timestamp
            ],
        )
        .map_err(|error| error.to_string())?;
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET status = 'pending', last_error = NULL, updated_at = ?1
            WHERE local_product_id = ?2 AND status = 'blocked'
            ",
            params![now(), input.local_product_id],
        )
        .map_err(|error| error.to_string())?;

    get_mapping(connection, input.local_product_id)?
        .ok_or_else(|| "Mapping was saved but could not be read back from SQLite.".into())
}

pub fn delete_mapping(connection: &Connection, local_product_id: i64) -> Result<(), String> {
    connection
        .execute(
            "DELETE FROM motostock_product_mappings WHERE local_product_id = ?1",
            params![local_product_id],
        )
        .map_err(|error| error.to_string())?;
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET status = 'blocked', last_error = ?1, updated_at = ?2
            WHERE local_product_id = ?3 AND status IN ('pending', 'failed')
            ",
            params![
                "Product is not mapped to MotoStock.",
                now(),
                local_product_id
            ],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn queue_sale_item_event(
    transaction: &Transaction<'_>,
    input: SaleEventInput<'_>,
) -> Result<(), String> {
    // Product names are model identities, not local identities.  Keeping the
    // mapping lookup here prevents an unconfirmed text similarity from entering
    // the analytical copy and makes an unmapped event visibly blocked.
    let key = format!("motoboy-pos:sale-item:{}", input.sale_item_id);
    let mapping = mapping_for_transaction(transaction, input.product_id)?;
    let payload = SaleOutboxPayload {
        local_product_id: input.product_id,
        sale_item_id: input.sale_item_id,
        sale_date: input.sale_date.to_string(),
        quantity_sold: input.quantity_sold,
        unit_price_brl: input.unit_price_brl,
        total_revenue_brl: input.total_revenue_brl,
        discount_pct: input.discount_pct,
        current_stock_snapshot: input.current_stock_snapshot,
        supplier_lead_time_days: mapping.as_ref().map(|item| item.1),
        product_name: mapping.as_ref().map(|item| item.0.clone()),
        external_id: key.clone(),
        idempotency_key: key.clone(),
    };
    insert_outbox_event(
        transaction,
        "sale_item",
        &key,
        Some(input.product_id),
        &to_string(&payload).map_err(|error| error.to_string())?,
        mapping.is_some(),
    )
}

pub fn queue_inventory_snapshot_event(
    transaction: &Transaction<'_>,
    aggregate_key: &str,
    product_id: i64,
    quantity_on_hand: i64,
    observed_at: &str,
) -> Result<(), String> {
    let mapping = mapping_for_transaction(transaction, product_id)?;
    let payload = InventoryOutboxPayload {
        local_product_id: product_id,
        quantity_on_hand,
        supplier_lead_time_days: mapping.as_ref().map(|item| item.1),
        observed_at: observed_at.to_string(),
        product_name: mapping.as_ref().map(|item| item.0.clone()),
        external_id: aggregate_key.to_string(),
        idempotency_key: aggregate_key.to_string(),
    };
    insert_outbox_event(
        transaction,
        "inventory_snapshot",
        aggregate_key,
        Some(product_id),
        &to_string(&payload).map_err(|error| error.to_string())?,
        mapping.is_some(),
    )
}

fn mapping_for_transaction(
    transaction: &Transaction<'_>,
    product_id: i64,
) -> Result<Option<(String, i64)>, String> {
    transaction
        .query_row(
            "
            SELECT motostock_product_name, supplier_lead_time_days
            FROM motostock_product_mappings
            WHERE local_product_id = ?1
            ",
            params![product_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|error| error.to_string())
}

fn insert_outbox_event(
    transaction: &Transaction<'_>,
    event_type: &str,
    aggregate_key: &str,
    local_product_id: Option<i64>,
    payload_json: &str,
    mapped: bool,
) -> Result<(), String> {
    let timestamp = now();
    let status = if mapped { "pending" } else { "blocked" };
    let last_error = if mapped {
        None
    } else {
        Some("Product is not mapped to MotoStock.")
    };
    transaction
        .execute(
            "
            INSERT INTO motostock_sync_outbox(
                event_type, aggregate_key, local_product_id, payload_json, status,
                attempt_count, last_error, created_at, updated_at, synced_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, ?7, NULL)
            ON CONFLICT(aggregate_key) DO NOTHING
            ",
            params![
                event_type,
                aggregate_key,
                local_product_id,
                payload_json,
                status,
                last_error,
                timestamp
            ],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn list_outbox_events(
    connection: &Connection,
    status: &str,
    limit: i64,
) -> Result<Vec<MotoStockOutboxEvent>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT id, event_type, local_product_id, payload_json
            FROM motostock_sync_outbox
            WHERE status = ?1
            ORDER BY id ASC
            LIMIT ?2
            ",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map(params![status, limit], |row| {
            Ok(MotoStockOutboxEvent {
                id: row.get(0)?,
                event_type: row.get(1)?,
                local_product_id: row.get(2)?,
                payload_json: row.get(3)?,
            })
        })
        .map_err(|error| error.to_string())?;
    rows.map(|row| row.map_err(|error| error.to_string()))
        .collect()
}

pub fn mark_attempt(connection: &Connection, event_id: i64) -> Result<(), String> {
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET attempt_count = attempt_count + 1, updated_at = ?1
            WHERE id = ?2
            ",
            params![now(), event_id],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn mark_synced(connection: &Connection, event_id: i64) -> Result<(), String> {
    let timestamp = now();
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET status = 'synced', last_error = NULL, updated_at = ?1, synced_at = ?1
            WHERE id = ?2
            ",
            params![timestamp, event_id],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn mark_failed(connection: &Connection, event_id: i64, error: &str) -> Result<(), String> {
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET status = 'failed', last_error = ?1, updated_at = ?2
            WHERE id = ?3
            ",
            params![safe_error(error), now(), event_id],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn mark_blocked(connection: &Connection, event_id: i64, error: &str) -> Result<(), String> {
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET status = 'blocked', last_error = ?1, updated_at = ?2
            WHERE id = ?3
            ",
            params![safe_error(error), now(), event_id],
        )
        .map_err(|error| error.to_string())?;
    Ok(())
}

pub fn retry_failed(connection: &Connection) -> Result<i64, String> {
    connection
        .execute(
            "
            UPDATE motostock_sync_outbox
            SET status = 'pending', last_error = NULL, updated_at = ?1
            WHERE status = 'failed'
            ",
            params![now()],
        )
        .map(|count| count as i64)
        .map_err(|error| error.to_string())
}

pub fn get_sync_status(connection: &Connection) -> Result<MotoStockSyncStatus, String> {
    let count = |event_type: Option<&str>, status: &str| -> Result<i64, String> {
        match event_type {
            Some(event_type) => connection
                .query_row(
                    "SELECT COUNT(*) FROM motostock_sync_outbox WHERE event_type = ?1 AND status = ?2",
                    params![event_type, status],
                    |row| row.get(0),
                )
                .map_err(|error| error.to_string()),
            None => connection
                .query_row(
                    "SELECT COUNT(*) FROM motostock_sync_outbox WHERE status = ?1",
                    params![status],
                    |row| row.get(0),
                )
                .map_err(|error| error.to_string()),
        }
    };
    let last_sync_at = connection
        .query_row(
            "SELECT MAX(synced_at) FROM motostock_sync_outbox WHERE synced_at IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;
    let last_error = connection
        .query_row(
            "
            SELECT last_error FROM motostock_sync_outbox
            WHERE last_error IS NOT NULL
            ORDER BY updated_at DESC, id DESC
            LIMIT 1
            ",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;

    Ok(MotoStockSyncStatus {
        pending_sales: count(Some("sale_item"), "pending")?,
        pending_inventory_snapshots: count(Some("inventory_snapshot"), "pending")?,
        blocked: count(None, "blocked")?,
        failed: count(None, "failed")?,
        synced: count(None, "synced")?,
        last_sync_at,
        last_error,
    })
}

pub fn backfill_sales(connection: &mut Connection) -> Result<MotoStockBackfillResult, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| error.to_string())?;
    let mut statement = transaction
        .prepare(
            "
            SELECT si.id, si.product_id, s.created_at, si.quantity, si.unit_price,
                   si.total_price, s.discount, s.subtotal
            FROM sale_items si
            INNER JOIN sales s ON s.id = si.sale_id
            LEFT JOIN motostock_sync_outbox o
                ON o.aggregate_key = 'motoboy-pos:sale-item:' || si.id
            WHERE o.id IS NULL
            ORDER BY si.id ASC
            ",
        )
        .map_err(|error| error.to_string())?;
    let rows: Vec<HistoricalSaleRow> = statement
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
            ))
        })
        .map_err(|error| error.to_string())?
        .collect::<Result<_, _>>()
        .map_err(|error| error.to_string())?;
    drop(statement);

    let mut result = MotoStockBackfillResult::default();
    for (
        sale_item_id,
        product_id,
        created_at,
        quantity,
        unit_price,
        item_total,
        discount,
        subtotal,
    ) in rows
    {
        let discount_pct = if subtotal > 0.0 {
            discount / subtotal * 100.0
        } else {
            0.0
        };
        let net_revenue = if subtotal > 0.0 {
            (item_total - (discount * item_total / subtotal)).max(0.0)
        } else {
            item_total
        };
        queue_sale_item_event(
            &transaction,
            SaleEventInput {
                sale_item_id,
                product_id,
                sale_date: created_at.split('T').next().unwrap_or(&created_at),
                quantity_sold: quantity,
                unit_price_brl: unit_price,
                total_revenue_brl: net_revenue,
                discount_pct,
                current_stock_snapshot: None,
            },
        )?;
        if mapping_for_transaction(&transaction, product_id)?.is_some() {
            result.created += 1;
        } else {
            result.blocked += 1;
        }
    }
    transaction.commit().map_err(|error| error.to_string())?;
    Ok(result)
}

pub fn queue_current_inventory_snapshots(
    connection: &mut Connection,
) -> Result<MotoStockBackfillResult, String> {
    let transaction = connection
        .transaction()
        .map_err(|error| error.to_string())?;
    let mut statement = transaction
        .prepare(
            "
            SELECT p.id, p.stock_quantity, p.updated_at
            FROM products p
            WHERE p.active = 1
            ORDER BY p.id
            ",
        )
        .map_err(|error| error.to_string())?;
    let rows: Vec<(i64, i64, String)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|error| error.to_string())?
        .collect::<Result<_, _>>()
        .map_err(|error| error.to_string())?;
    drop(statement);

    let mut result = MotoStockBackfillResult::default();
    for (product_id, quantity, updated_at) in rows {
        let key = format!("motoboy-pos:inventory:{product_id}:{updated_at}");
        let already_exists: Option<i64> = transaction
            .query_row(
                "SELECT id FROM motostock_sync_outbox WHERE aggregate_key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        if already_exists.is_some() {
            result.skipped += 1;
            continue;
        }
        queue_inventory_snapshot_event(&transaction, &key, product_id, quantity, &updated_at)?;
        if mapping_for_transaction(&transaction, product_id)?.is_some() {
            result.created += 1;
        } else {
            result.blocked += 1;
        }
    }
    transaction.commit().map_err(|error| error.to_string())?;
    Ok(result)
}

fn safe_error(error: &str) -> String {
    error.chars().take(500).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{migrations::run_migrations, seed::seed_database};
    use crate::models::sale::{SaleInput, SaleInputItem};
    use crate::models::stock::StockAdjustmentInput;
    use crate::repositories::{sale_repository, stock_repository};
    use rusqlite::Connection;

    fn test_connection() -> Connection {
        let connection = Connection::open_in_memory().expect("in-memory SQLite should open");
        connection
            .pragma_update(None, "foreign_keys", "ON")
            .expect("foreign keys should be enabled");
        run_migrations(&connection).expect("migrations should run");
        seed_database(&connection).expect("seed should run");
        connection
    }

    fn product_id(connection: &Connection, sku: &str) -> i64 {
        connection
            .query_row(
                "SELECT id FROM products WHERE sku = ?1",
                params![sku],
                |row| row.get(0),
            )
            .expect("seeded product should exist")
    }

    #[test]
    fn mappings_and_unmapped_products_are_explicit() {
        let connection = test_connection();
        let product_id = product_id(&connection, "BAG-DEL-45");

        assert_eq!(
            list_unmapped_products(&connection)
                .expect("unmapped query")
                .len(),
            8
        );
        let mapping = save_mapping(
            &connection,
            &MotoStockProductMappingInput {
                local_product_id: product_id,
                motostock_product_name: "Bag Delivery 45L".into(),
                supplier_lead_time_days: 7,
            },
        )
        .expect("mapping should save");

        assert_eq!(mapping.local_product_id, product_id);
        assert_eq!(list_mappings(&connection).expect("mapping query").len(), 1);
        assert_eq!(
            list_unmapped_products(&connection)
                .expect("unmapped query")
                .len(),
            7
        );

        delete_mapping(&connection, product_id).expect("mapping should delete");
        assert!(get_mapping(&connection, product_id)
            .expect("mapping lookup")
            .is_none());
    }

    #[test]
    fn sale_and_stock_adjustment_queue_events_atomically() {
        let mut connection = test_connection();
        let product_id = product_id(&connection, "BAG-DEL-45");

        let sale = sale_repository::create_sale(
            &mut connection,
            SaleInput {
                items: vec![SaleInputItem {
                    product_id,
                    quantity: 1,
                }],
                discount: 10.0,
                payment_method: "PIX".into(),
            },
        )
        .expect("local sale should succeed");

        let sale_event: (String, String) = connection
            .query_row(
                "SELECT status, payload_json FROM motostock_sync_outbox WHERE event_type = 'sale_item'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("sale outbox event should exist");
        assert_eq!(sale_event.0, "blocked");
        let payload: SaleOutboxPayload =
            serde_json::from_str(&sale_event.1).expect("sale payload should be JSON");
        assert_eq!(payload.sale_item_id, sale.items[0].id);
        assert_eq!(payload.current_stock_snapshot, Some(11));
        assert!((payload.total_revenue_brl - 159.9).abs() < 0.01);

        save_mapping(
            &connection,
            &MotoStockProductMappingInput {
                local_product_id: product_id,
                motostock_product_name: "Bag Delivery 45L".into(),
                supplier_lead_time_days: 7,
            },
        )
        .expect("mapping should unblock event");
        let status = get_sync_status(&connection).expect("status should load");
        assert_eq!(status.pending_sales, 1);
        assert_eq!(status.blocked, 0);

        let movement = stock_repository::adjust_stock(
            &mut connection,
            StockAdjustmentInput {
                product_id,
                new_quantity: 20,
                reason: "Inventory count".into(),
            },
        )
        .expect("stock adjustment should succeed");
        assert_eq!(movement.new_quantity, 20);
        let status = get_sync_status(&connection).expect("status should load");
        assert_eq!(status.pending_inventory_snapshots, 1);
    }

    #[test]
    fn aggregate_keys_and_backfill_are_idempotent() {
        let mut connection = test_connection();
        let product_id = product_id(&connection, "BAG-DEL-45");
        save_mapping(
            &connection,
            &MotoStockProductMappingInput {
                local_product_id: product_id,
                motostock_product_name: "Bag Delivery 45L".into(),
                supplier_lead_time_days: 7,
            },
        )
        .expect("mapping should save");

        let first = queue_current_inventory_snapshots(&mut connection)
            .expect("current inventory should queue");
        let second =
            queue_current_inventory_snapshots(&mut connection).expect("retry should be safe");
        assert_eq!(first.created, 1);
        assert_eq!(second.skipped, 8);

        let before: i64 = connection
            .query_row("SELECT COUNT(*) FROM motostock_sync_outbox", [], |row| {
                row.get(0)
            })
            .expect("outbox count");
        let failed_sale = sale_repository::create_sale(
            &mut connection,
            SaleInput {
                items: vec![SaleInputItem {
                    product_id: 99999,
                    quantity: 1,
                }],
                discount: 0.0,
                payment_method: "PIX".into(),
            },
        );
        assert!(failed_sale.is_err());
        let after: i64 = connection
            .query_row("SELECT COUNT(*) FROM motostock_sync_outbox", [], |row| {
                row.get(0)
            })
            .expect("outbox count");
        assert_eq!(before, after);
    }
}
