use chrono::Utc;
use rusqlite::{params, Connection};

struct SeedProduct<'a> {
    name: &'a str,
    sku: &'a str,
    category: &'a str,
    description: &'a str,
    cost_price: f64,
    sale_price: f64,
    stock_quantity: i64,
    minimum_stock: i64,
}

pub fn seed_database(connection: &Connection) -> rusqlite::Result<()> {
    let count: i64 = connection.query_row("SELECT COUNT(*) FROM products", [], |row| row.get(0))?;
    if count > 0 {
        return Ok(());
    }

    let now = Utc::now().to_rfc3339();
    let products = vec![
        SeedProduct {
            name: "Capacete Pro Tork Evolution",
            sku: "CAP-PT-EVO",
            category: "Capacetes",
            description: "Capacete fechado com viseira cristal e acabamento urbano.",
            cost_price: 128.90,
            sale_price: 219.90,
            stock_quantity: 8,
            minimum_stock: 3,
        },
        SeedProduct {
            name: "Bag Entregador 45L",
            sku: "BAG-DEL-45",
            category: "Bags de Entrega",
            description: "Bag termica reforcada para entregas de aplicativo.",
            cost_price: 94.00,
            sale_price: 169.90,
            stock_quantity: 12,
            minimum_stock: 4,
        },
        SeedProduct {
            name: "Suporte de Celular Reforcado",
            sku: "SUP-CEL-REF",
            category: "Suportes",
            description: "Suporte articulado para guidao com trava de seguranca.",
            cost_price: 22.50,
            sale_price: 49.90,
            stock_quantity: 18,
            minimum_stock: 5,
        },
        SeedProduct {
            name: "Capa de Chuva Motoboy PVC",
            sku: "CAPA-PVC-MB",
            category: "Capas de Chuva",
            description: "Capa de chuva PVC resistente para jornada de entregas.",
            cost_price: 41.00,
            sale_price: 79.90,
            stock_quantity: 10,
            minimum_stock: 4,
        },
        SeedProduct {
            name: "Luva Antiderrapante",
            sku: "LUVA-ANTD",
            category: "Luvas",
            description: "Luva com grip para pilotagem e uso diario.",
            cost_price: 17.80,
            sale_price: 39.90,
            stock_quantity: 22,
            minimum_stock: 6,
        },
        SeedProduct {
            name: "Elastico Aranha para Moto",
            sku: "ELAS-ARN-6",
            category: "Acessorios",
            description: "Elastico aranha com seis pontas para fixacao de cargas.",
            cost_price: 9.40,
            sale_price: 24.90,
            stock_quantity: 30,
            minimum_stock: 8,
        },
        SeedProduct {
            name: "Bau/Bauleto 45L",
            sku: "BAU-45L-PTO",
            category: "Acessorios",
            description: "Bauleto 45L preto para moto com base de fixacao.",
            cost_price: 154.00,
            sale_price: 289.90,
            stock_quantity: 4,
            minimum_stock: 2,
        },
        SeedProduct {
            name: "Jaqueta Impermeavel",
            sku: "JAQ-IMP-MB",
            category: "Seguranca",
            description: "Jaqueta impermeavel com faixas refletivas.",
            cost_price: 76.00,
            sale_price: 149.90,
            stock_quantity: 6,
            minimum_stock: 3,
        },
    ];

    for product in products {
        connection.execute(
            "
            INSERT INTO products (
                name, sku, category, description, cost_price, sale_price,
                stock_quantity, minimum_stock, created_at, updated_at, active
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, 1)
            ",
            params![
                product.name,
                product.sku,
                product.category,
                product.description,
                product.cost_price,
                product.sale_price,
                product.stock_quantity,
                product.minimum_stock,
                now
            ],
        )?;

        let product_id = connection.last_insert_rowid();
        connection.execute(
            "
            INSERT INTO stock_movements (
                product_id, type, quantity, previous_quantity, new_quantity, reason, created_at
            )
            VALUES (?1, 'IN', ?2, 0, ?2, 'Initial seed stock', ?3)
            ",
            params![product_id, product.stock_quantity, now],
        )?;
    }

    Ok(())
}
