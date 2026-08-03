use rusqlite::Connection;

pub fn run_migrations(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            sku TEXT NOT NULL UNIQUE,
            category TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            cost_price REAL NOT NULL CHECK (cost_price >= 0),
            sale_price REAL NOT NULL CHECK (sale_price > 0),
            stock_quantity INTEGER NOT NULL CHECK (stock_quantity >= 0),
            minimum_stock INTEGER NOT NULL CHECK (minimum_stock >= 0),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            active INTEGER NOT NULL DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS sales (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sale_number TEXT NOT NULL UNIQUE,
            subtotal REAL NOT NULL CHECK (subtotal >= 0),
            discount REAL NOT NULL DEFAULT 0 CHECK (discount >= 0),
            total REAL NOT NULL CHECK (total >= 0),
            payment_method TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sale_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sale_id INTEGER NOT NULL,
            product_id INTEGER NOT NULL,
            product_name_snapshot TEXT NOT NULL,
            quantity INTEGER NOT NULL CHECK (quantity > 0),
            unit_price REAL NOT NULL CHECK (unit_price >= 0),
            total_price REAL NOT NULL CHECK (total_price >= 0),
            FOREIGN KEY (sale_id) REFERENCES sales(id) ON DELETE CASCADE,
            FOREIGN KEY (product_id) REFERENCES products(id)
        );

        CREATE TABLE IF NOT EXISTS stock_movements (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            product_id INTEGER NOT NULL,
            type TEXT NOT NULL CHECK (type IN ('IN', 'OUT', 'ADJUSTMENT', 'SALE')),
            quantity INTEGER NOT NULL CHECK (quantity >= 0),
            previous_quantity INTEGER NOT NULL CHECK (previous_quantity >= 0),
            new_quantity INTEGER NOT NULL CHECK (new_quantity >= 0),
            reason TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (product_id) REFERENCES products(id)
        );

        CREATE INDEX IF NOT EXISTS idx_products_search ON products(name, sku, category);
        CREATE INDEX IF NOT EXISTS idx_sales_created_at ON sales(created_at);
        CREATE INDEX IF NOT EXISTS idx_sale_items_product_id ON sale_items(product_id);
        CREATE INDEX IF NOT EXISTS idx_stock_movements_product_id ON stock_movements(product_id);

        CREATE TABLE IF NOT EXISTS motostock_settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            api_base_url TEXT NOT NULL,
            api_timeout_seconds INTEGER NOT NULL CHECK (api_timeout_seconds BETWEEN 1 AND 120),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS motostock_product_mappings (
            local_product_id INTEGER PRIMARY KEY,
            motostock_product_name TEXT NOT NULL,
            supplier_lead_time_days INTEGER NOT NULL CHECK (supplier_lead_time_days >= 1),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (local_product_id) REFERENCES products(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS motostock_sync_outbox (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            event_type TEXT NOT NULL CHECK (event_type IN ('sale_item', 'inventory_snapshot')),
            aggregate_key TEXT NOT NULL UNIQUE,
            local_product_id INTEGER,
            payload_json TEXT NOT NULL,
            status TEXT NOT NULL CHECK (status IN ('pending', 'blocked', 'failed', 'synced')),
            attempt_count INTEGER NOT NULL DEFAULT 0 CHECK (attempt_count >= 0),
            last_error TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            synced_at TEXT,
            FOREIGN KEY (local_product_id) REFERENCES products(id) ON DELETE SET NULL
        );

        CREATE INDEX IF NOT EXISTS idx_motostock_outbox_status_id
            ON motostock_sync_outbox(status, id);
        CREATE INDEX IF NOT EXISTS idx_motostock_outbox_product_status
            ON motostock_sync_outbox(local_product_id, status);
        ",
    )
}
