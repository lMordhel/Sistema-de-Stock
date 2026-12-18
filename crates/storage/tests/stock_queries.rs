use stock_core::{
    InventoryRepository, MovementType, NewMovement, NewProduct, NewVariant, ProductRepository,
};
use stock_storage::SqliteStorage;

async fn storage() -> SqliteStorage {
    SqliteStorage::in_memory().await.expect("in-memory storage")
}

fn new_product(sku: &str, name: &str) -> NewProduct {
    NewProduct {
        name: name.into(),
        category_id: None,
        unit: "unit".into(),
        purchase_price_cents: 100,
        sale_price_cents: 200,
        image_path: None,
        variants: vec![NewVariant {
            size: None,
            color: None,
            sku: sku.into(),
            barcode: None,
        }],
    }
}

fn entrada(variant_id: i64, quantity: i64) -> NewMovement {
    NewMovement {
        variant_id,
        movement_type: MovementType::Entrada,
        quantity,
        reference: None,
        note: None,
    }
}

fn salida(variant_id: i64, quantity: i64) -> NewMovement {
    NewMovement {
        variant_id,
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
    let variant = storage.list_variants(product.id).await.unwrap().remove(0);

    let listed = storage.list_variants_with_stock(None).await.unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].variant, variant);
    assert_eq!(listed[0].stock_quantity, 0);
}

#[tokio::test]
async fn list_variants_with_stock_returns_quantity_after_entrada_y_salida_in_stable_order() {
    let storage = storage().await;
    let producto_a = storage
        .create_product(&new_product("SKU-A", "Producto A"))
        .await
        .unwrap();
    let producto_b = storage
        .create_product(&new_product("SKU-B", "Producto B"))
        .await
        .unwrap();
    let variant_a = storage
        .list_variants(producto_a.id)
        .await
        .unwrap()
        .remove(0);
    let variant_b = storage
        .list_variants(producto_b.id)
        .await
        .unwrap()
        .remove(0);

    storage
        .register_movement(&entrada(variant_a.id, 10))
        .await
        .unwrap();
    storage
        .register_movement(&salida(variant_a.id, 4))
        .await
        .unwrap();
    storage
        .register_movement(&entrada(variant_b.id, 7))
        .await
        .unwrap();

    let listed = storage.list_variants_with_stock(None).await.unwrap();

    assert_eq!(
        listed.iter().map(|v| v.variant.id).collect::<Vec<_>>(),
        vec![variant_a.id, variant_b.id]
    );
    assert_eq!(listed[0].variant, variant_a);
    assert_eq!(listed[0].stock_quantity, 6);
    assert_eq!(listed[1].variant, variant_b);
    assert_eq!(listed[1].stock_quantity, 7);

    let filtered = storage
        .list_variants_with_stock(Some(producto_b.id))
        .await
        .unwrap();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].variant.id, variant_b.id);
    assert_eq!(filtered[0].stock_quantity, 7);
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

    let variants_sin = storage.list_variants(sin_stock.id).await.unwrap();
    let variants_bajo = storage.list_variants(bajo.id).await.unwrap();
    let variants_umbral = storage.list_variants(en_umbral.id).await.unwrap();
    let variants_suficiente = storage.list_variants(suficiente.id).await.unwrap();

    storage
        .register_movement(&entrada(variants_bajo[0].id, 4))
        .await
        .unwrap();
    storage
        .register_movement(&entrada(variants_umbral[0].id, 5))
        .await
        .unwrap();
    storage
        .register_movement(&entrada(variants_suficiente[0].id, 9))
        .await
        .unwrap();

    let low_stock = storage.low_stock_items().await.unwrap();

    assert_eq!(
        low_stock
            .iter()
            .map(|i| (
                i.variant_id,
                i.product_id,
                i.product_name.as_str(),
                i.sku.as_str(),
                i.size.as_deref(),
                i.color.as_deref(),
                i.label.as_str(),
                i.quantity,
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                variants_sin[0].id,
                sin_stock.id,
                "Sin stock",
                "SKU-0",
                None,
                None,
                "Único",
                0,
            ),
            (
                variants_bajo[0].id,
                bajo.id,
                "Bajo",
                "SKU-4",
                None,
                None,
                "Único",
                4,
            ),
        ]
    );
}
