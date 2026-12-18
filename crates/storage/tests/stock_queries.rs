use stock_core::{
    DashboardRepository, InventoryRepository, MovementType, NewMovement, NewProduct,
    ProductRepository,
};
use stock_storage::SqliteStorage;

async fn storage() -> SqliteStorage {
    SqliteStorage::in_memory().await.expect("in-memory storage")
}

fn new_product(sku: &str, name: &str) -> NewProduct {
    NewProduct {
        sku: sku.into(),
        barcode: None,
        name: name.into(),
        category_id: None,
        unit: "unit".into(),
        purchase_price_cents: 100,
        sale_price_cents: 200,
        image_path: None,
    }
}

fn entrada(product_id: i64, quantity: i64) -> NewMovement {
    NewMovement {
        product_id,
        movement_type: MovementType::Entrada,
        quantity,
        reference: None,
        note: None,
    }
}

fn salida(product_id: i64, quantity: i64) -> NewMovement {
    NewMovement {
        product_id,
        movement_type: MovementType::Salida,
        quantity,
        reference: None,
        note: None,
    }
}

#[tokio::test]
async fn newly_created_product_reports_zero_stock() {
    let storage = storage().await;
    let product = storage
        .create_product(&new_product("SKU-Z", "Sin movimientos"))
        .await
        .unwrap();

    let listed = storage.list_products_with_stock().await.unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].product, product);
    assert_eq!(listed[0].stock_quantity, 0);
}

#[tokio::test]
async fn list_products_with_stock_returns_quantity_after_entrada_y_salida_in_stable_id_order() {
    let storage = storage().await;
    let producto_a = storage
        .create_product(&new_product("SKU-A", "Producto A"))
        .await
        .unwrap();
    let producto_b = storage
        .create_product(&new_product("SKU-B", "Producto B"))
        .await
        .unwrap();

    storage
        .register_movement(&entrada(producto_a.id, 10))
        .await
        .unwrap();
    storage
        .register_movement(&salida(producto_a.id, 4))
        .await
        .unwrap();
    storage
        .register_movement(&entrada(producto_b.id, 7))
        .await
        .unwrap();

    let listed = storage.list_products_with_stock().await.unwrap();

    assert_eq!(
        listed.iter().map(|p| p.product.id).collect::<Vec<_>>(),
        vec![producto_a.id, producto_b.id]
    );
    assert_eq!(listed[0].product, producto_a);
    assert_eq!(listed[0].stock_quantity, 6);
    assert_eq!(listed[1].product, producto_b);
    assert_eq!(listed[1].stock_quantity, 7);
}

#[tokio::test]
async fn low_stock_items_includes_zero_and_below_threshold_but_excludes_threshold() {
    let storage = storage().await;
    let sin_stock = storage
        .create_product(&new_product("SKU-0", "Sin stock"))
        .await
        .unwrap();
    let bajo = storage
        .create_product(&new_product("SKU-4", "Bajo"))
        .await
        .unwrap();
    let en_umbral = storage
        .create_product(&new_product("SKU-5", "En umbral"))
        .await
        .unwrap();
    let suficiente = storage
        .create_product(&new_product("SKU-9", "Suficiente"))
        .await
        .unwrap();

    storage
        .register_movement(&entrada(bajo.id, 4))
        .await
        .unwrap();
    storage
        .register_movement(&entrada(en_umbral.id, 5))
        .await
        .unwrap();
    storage
        .register_movement(&entrada(suficiente.id, 9))
        .await
        .unwrap();

    let low_stock = storage.low_stock_items().await.unwrap();

    assert_eq!(
        low_stock
            .iter()
            .map(|i| (i.product_id, i.sku.as_str(), i.name.as_str(), i.quantity))
            .collect::<Vec<_>>(),
        vec![
            (sin_stock.id, "SKU-0", "Sin stock", 0),
            (bajo.id, "SKU-4", "Bajo", 4),
        ]
    );
}
