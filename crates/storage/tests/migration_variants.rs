use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};

async fn pool_with_0001() -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .in_memory(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("in-memory pool");
    sqlx::raw_sql(include_str!("../migrations/0001_init.sql"))
        .execute(&pool)
        .await
        .expect("apply 0001");
    pool
}

async fn apply_0002(pool: &SqlitePool) {
    let mut tx = pool.begin().await.expect("begin");
    sqlx::raw_sql(include_str!("../migrations/0002_variants.sql"))
        .execute(&mut *tx)
        .await
        .expect("apply 0002");
    tx.commit().await.expect("commit 0002");
}

#[tokio::test]
async fn migration_0002_preserves_products_stock_and_movements_with_default_variant() {
    let pool = pool_with_0001().await;

    sqlx::query("INSERT INTO categories (id, name, description) VALUES (1, 'Ropa', 'Textiles')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO products (id, sku, barcode, name, category_id, unit, \
         purchase_price_cents, sale_price_cents, image_path, created_at, updated_at) \
         VALUES (1, 'CAM-1', '7790001', 'Camisa', 1, 'unit', 500, 1000, 'camisa.png', \
         '2026-01-01 00:00:00', '2026-01-02 00:00:00'), \
         (2, 'PANT-1', NULL, 'Pantalón', NULL, 'unit', 300, 800, NULL, \
         '2026-01-03 00:00:00', '2026-01-03 00:00:00')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO stock (product_id, quantity) VALUES (1, 7), (2, 0)")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO stock_movements (id, product_id, movement_type, quantity, reference, note, created_at) \
         VALUES (10, 1, 'entrada', 7, 'FAC-1', 'compra', '2026-01-01 10:00:00'), \
         (11, 2, 'entrada', 2, NULL, NULL, '2026-01-04 10:00:00')",
    )
    .execute(&pool)
    .await
    .unwrap();

    apply_0002(&pool).await;

    // products lost sku/barcode but kept every business row and timestamp.
    let product_columns: Vec<String> = sqlx::query("PRAGMA table_info(products)")
        .fetch_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get::<String, _>("name"))
        .collect();
    assert!(!product_columns.iter().any(|c| c == "sku"));
    assert!(!product_columns.iter().any(|c| c == "barcode"));
    assert!(product_columns.iter().any(|c| c == "category_id"));
    assert!(product_columns.iter().any(|c| c == "sale_price_cents"));

    let products = sqlx::query(
        "SELECT id, name, category_id, unit, purchase_price_cents, sale_price_cents, \
         image_path, created_at, updated_at FROM products ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(products.len(), 2);
    assert_eq!(products[0].get::<i64, _>("id"), 1);
    assert_eq!(products[0].get::<String, _>("name"), "Camisa");
    assert_eq!(products[0].get::<Option<i64>, _>("category_id"), Some(1));
    assert_eq!(products[0].get::<i64, _>("purchase_price_cents"), 500);
    assert_eq!(products[0].get::<i64, _>("sale_price_cents"), 1000);
    assert_eq!(
        products[0]
            .get::<Option<String>, _>("image_path")
            .as_deref(),
        Some("camisa.png")
    );
    assert_eq!(
        products[0].get::<String, _>("created_at"),
        "2026-01-01 00:00:00"
    );
    assert_eq!(
        products[0].get::<String, _>("updated_at"),
        "2026-01-02 00:00:00"
    );
    assert_eq!(products[1].get::<String, _>("name"), "Pantalón");
    assert_eq!(products[1].get::<Option<i64>, _>("category_id"), None);

    let variants = sqlx::query(
        "SELECT id, product_id, size, color, sku, barcode, label, is_default \
         FROM product_variants ORDER BY product_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(variants.len(), 2);
    assert_eq!(variants[0].get::<i64, _>("product_id"), 1);
    assert_eq!(variants[0].get::<Option<String>, _>("size"), None);
    assert_eq!(variants[0].get::<Option<String>, _>("color"), None);
    assert_eq!(variants[0].get::<String, _>("sku"), "CAM-1");
    assert_eq!(
        variants[0].get::<Option<String>, _>("barcode").as_deref(),
        Some("7790001")
    );
    assert_eq!(variants[0].get::<String, _>("label"), "Único");
    assert_eq!(variants[0].get::<i64, _>("is_default"), 1);
    assert_eq!(variants[1].get::<i64, _>("product_id"), 2);
    assert_eq!(variants[1].get::<String, _>("sku"), "PANT-1");
    assert_eq!(variants[1].get::<Option<String>, _>("barcode"), None);
    assert_eq!(variants[1].get::<String, _>("label"), "Único");
    assert_eq!(variants[1].get::<i64, _>("is_default"), 1);
    let variant_camisa = variants[0].get::<i64, _>("id");
    let variant_pantalon = variants[1].get::<i64, _>("id");

    let stock = sqlx::query("SELECT variant_id, quantity FROM stock ORDER BY variant_id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(stock.len(), 2);
    assert_eq!(stock[0].get::<i64, _>("variant_id"), variant_camisa);
    assert_eq!(stock[0].get::<i64, _>("quantity"), 7);
    assert_eq!(stock[1].get::<i64, _>("variant_id"), variant_pantalon);
    assert_eq!(stock[1].get::<i64, _>("quantity"), 0);

    let stock_columns: Vec<String> = sqlx::query("PRAGMA table_info(stock)")
        .fetch_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get::<String, _>("name"))
        .collect();
    assert!(stock_columns.iter().any(|c| c == "variant_id"));
    assert!(!stock_columns.iter().any(|c| c == "product_id"));

    let movements = sqlx::query(
        "SELECT id, variant_id, movement_type, quantity, reference, note, created_at \
         FROM stock_movements ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(movements.len(), 2);
    assert_eq!(movements[0].get::<i64, _>("id"), 10);
    assert_eq!(movements[0].get::<i64, _>("variant_id"), variant_camisa);
    assert_eq!(movements[0].get::<String, _>("movement_type"), "entrada");
    assert_eq!(movements[0].get::<i64, _>("quantity"), 7);
    assert_eq!(
        movements[0]
            .get::<Option<String>, _>("reference")
            .as_deref(),
        Some("FAC-1")
    );
    assert_eq!(
        movements[0].get::<Option<String>, _>("note").as_deref(),
        Some("compra")
    );
    assert_eq!(
        movements[0].get::<String, _>("created_at"),
        "2026-01-01 10:00:00"
    );
    assert_eq!(movements[1].get::<i64, _>("id"), 11);
    assert_eq!(movements[1].get::<i64, _>("variant_id"), variant_pantalon);

    let movement_columns: Vec<String> = sqlx::query("PRAGMA table_info(stock_movements)")
        .fetch_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get::<String, _>("name"))
        .collect();
    assert!(movement_columns.iter().any(|c| c == "variant_id"));
    assert!(!movement_columns.iter().any(|c| c == "product_id"));

    let fk_violations = sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(
        fk_violations.is_empty(),
        "foreign key violations after 0002"
    );

    // Cascades still work on the rebuilt schema.
    sqlx::query("DELETE FROM product_variants WHERE id = ?")
        .bind(variant_camisa)
        .execute(&pool)
        .await
        .unwrap();
    let remaining_stock = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM stock")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining_stock, 1);
    let remaining_movements = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM stock_movements")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining_movements, 1);

    // Future inserts continue after the highest migrated id.
    let new_variant_id = sqlx::query(
        "INSERT INTO product_variants (product_id, sku, label) VALUES (2, 'PANT-2', 'Único')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();
    assert!(new_variant_id > variant_pantalon);
}
