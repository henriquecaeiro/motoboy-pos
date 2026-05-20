use rusqlite::Connection;

pub fn run_migrations(connection: &Connection) -> rusqlite::Result<()> {
    // The receipt tables keep product snapshots so old sales stay readable after product edits.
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
        ",
    )
}
