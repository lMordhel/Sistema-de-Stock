use stock_common::StockError;
use stock_core::{
    CategoryRepository, DashboardRepository, InventoryRepository, MovementType, NewCategory,
    NewMovement, NewProduct, NewVariant, Product, ProductRepository, ProductVariant, UpdateProduct,
};
use stock_storage::SqliteStorage;

async fn storage() -> SqliteStorage {
    SqliteStorage::in_memory().await.expect("in-memory storage")
}

fn new_product(sku: &str, name: &str, sale_price_cents: i64) -> NewProduct {
    NewProduct {
        name: name.into(),
        category_id: None,
        unit: "unit".into(),
        purchase_price_cents: 0,
        sale_price_cents,
        image_path: None,
        variants: vec![NewVariant {
            size: None,
            color: None,
            sku: sku.into(),
            barcode: None,
        }],
    }
}

async fn create_with_default(
    storage: &SqliteStorage,
    sku: &str,
    name: &str,
    sale_price_cents: i64,
) -> (Product, ProductVariant) {
    let product = storage
        .create_product(&new_product(sku, name, sale_price_cents))
        .await
        .unwrap();
    let mut variants = storage.list_variants(product.id).await.unwrap();
    assert_eq!(variants.len(), 1);
    (product, variants.remove(0))
}

fn movement(variant_id: i64, movement_type: MovementType, quantity: i64) -> NewMovement {
    NewMovement {
        variant_id,
        movement_type,
        quantity,
        reference: None,
        note: None,
    }
}

#[tokio::test]
async fn movement_entrada_devolucion_salida_update_stock() {
    let storage = storage().await;
    let (product, variant) = create_with_default(&storage, "SKU-1", "Agua", 1000).await;

    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 0);

    let entrada = storage
        .register_movement(&movement(variant.id, MovementType::Entrada, 10))
        .await
        .unwrap();
    assert_eq!(entrada.variant_id, variant.id);
    assert_eq!(entrada.product_id, product.id);
    assert_eq!(entrada.product_name, "Agua");
    assert_eq!(entrada.sku, "SKU-1");
    assert_eq!(entrada.variant_label, "Único");
    assert_eq!(entrada.movement_type, MovementType::Entrada);
    assert_eq!(entrada.quantity, 10);
    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 10);

    storage
        .register_movement(&movement(variant.id, MovementType::Devolucion, 3))
        .await
        .unwrap();
    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 13);

    storage
        .register_movement(&movement(variant.id, MovementType::Salida, 5))
        .await
        .unwrap();
    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 8);

    let movements = storage
        .list_movements(Some(product.id), None, None)
        .await
        .unwrap();
    assert_eq!(movements.len(), 3);
    assert_eq!(
        movements.iter().map(|m| m.id).collect::<Vec<_>>(),
        vec![3, 2, 1]
    );
}

#[tokio::test]
async fn salida_that_would_go_negative_fails_and_keeps_state_intact() {
    let storage = storage().await;
    let (_product, variant) = create_with_default(&storage, "SKU-2", "Arroz", 1200).await;
    storage
        .register_movement(&movement(variant.id, MovementType::Entrada, 5))
        .await
        .unwrap();

    let err = storage
        .register_movement(&movement(variant.id, MovementType::Salida, 6))
        .await
        .unwrap_err();
    assert_eq!(
        err,
        StockError::InsufficientStock {
            product_id: variant.id,
            available: 5,
            requested: 6,
        }
    );

    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 5);
    assert_eq!(
        storage
            .list_movements(None, None, None)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn ajuste_positive_negative_and_negative_result_rejected() {
    let storage = storage().await;
    let (_product, variant) = create_with_default(&storage, "SKU-3", "Fideos", 800).await;
    storage
        .register_movement(&movement(variant.id, MovementType::Entrada, 10))
        .await
        .unwrap();

    storage
        .register_movement(&movement(variant.id, MovementType::Ajuste, 5))
        .await
        .unwrap();
    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 15);

    storage
        .register_movement(&movement(variant.id, MovementType::Ajuste, -3))
        .await
        .unwrap();
    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 12);

    let err = storage
        .register_movement(&movement(variant.id, MovementType::Ajuste, -13))
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        StockError::InsufficientStock {
            product_id,
            available: 12,
            ..
        } if product_id == variant.id
    ));

    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 12);
    assert_eq!(
        storage
            .list_movements(None, None, None)
            .await
            .unwrap()
            .len(),
        3
    );
}

#[tokio::test]
async fn non_positive_quantities_are_rejected_without_side_effects() {
    let storage = storage().await;
    let (_product, variant) = create_with_default(&storage, "SKU-4", "Aceite", 900).await;
    storage
        .register_movement(&movement(variant.id, MovementType::Entrada, 10))
        .await
        .unwrap();

    for (movement_type, quantity) in [
        (MovementType::Entrada, 0),
        (MovementType::Entrada, -1),
        (MovementType::Salida, 0),
        (MovementType::Salida, -1),
        (MovementType::Devolucion, 0),
        (MovementType::Devolucion, -1),
        (MovementType::Ajuste, 0),
    ] {
        let err = storage
            .register_movement(&movement(variant.id, movement_type, quantity))
            .await
            .unwrap_err();
        assert!(
            matches!(err, StockError::Validation(_)),
            "expected Validation for {movement_type:?} {quantity}, got {err:?}"
        );
    }

    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 10);
    assert_eq!(
        storage
            .list_movements(None, None, None)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn validation_and_conflicts_for_categories_and_products() {
    let storage = storage().await;

    let category = storage
        .create_category(&NewCategory {
            name: "Bebidas".into(),
            description: Some("Líquidos".into()),
        })
        .await
        .unwrap();
    assert_eq!(category.name, "Bebidas");

    let duplicate_category = storage
        .create_category(&NewCategory {
            name: "Bebidas".into(),
            description: None,
        })
        .await
        .unwrap_err();
    assert!(matches!(duplicate_category, StockError::Conflict(_)));

    for name in ["", "   "] {
        let err = storage
            .create_category(&NewCategory {
                name: name.into(),
                description: None,
            })
            .await
            .unwrap_err();
        assert!(matches!(err, StockError::Validation(_)));
    }

    let product = storage
        .create_product(&new_product("SKU-5", "Jugo", 1500))
        .await
        .unwrap();

    let duplicate_sku = storage
        .create_product(&new_product("SKU-5", "Otro", 100))
        .await
        .unwrap_err();
    assert!(matches!(duplicate_sku, StockError::Conflict(_)));

    let invalid_cases = [
        new_product("SKU-6", "", 100),
        new_product("", "Vacío", 100),
        new_product("   ", "Vacío", 100),
        {
            let mut p = new_product("SKU-7", "Unidad vacía", 100);
            p.unit = "".into();
            p
        },
        {
            let mut p = new_product("SKU-8", "Compra negativa", 100);
            p.purchase_price_cents = -1;
            p
        },
        new_product("SKU-9", "Venta negativa", -1),
    ];
    for invalid in invalid_cases {
        let err = storage.create_product(&invalid).await.unwrap_err();
        assert!(
            matches!(err, StockError::Validation(_)),
            "expected Validation for {}, got {err:?}",
            invalid.name
        );
    }

    assert_eq!(storage.list_categories().await.unwrap().len(), 1);
    let products = storage.list_products().await.unwrap();
    assert_eq!(products.len(), 1);
    assert_eq!(products[0].id, product.id);

    // Update must also enforce validation.
    let mut update = UpdateProduct {
        name: "Jugo actualizado".into(),
        category_id: Some(category.id),
        unit: "unit".into(),
        purchase_price_cents: 500,
        sale_price_cents: 1500,
        image_path: None,
    };
    let updated = storage.update_product(product.id, &update).await.unwrap();
    assert_eq!(updated.name, "Jugo actualizado");
    assert_eq!(updated.category_id, Some(category.id));

    update.name = "".into();
    let err = storage
        .update_product(product.id, &update)
        .await
        .unwrap_err();
    assert!(matches!(err, StockError::Validation(_)));
}

#[tokio::test]
async fn creating_product_initializes_stock_and_deleting_product_cascades() {
    let storage = storage().await;
    let product = storage
        .create_product(&new_product("SKU-10", "Azúcar", 700))
        .await
        .unwrap();
    let variants = storage.list_variants(product.id).await.unwrap();
    assert_eq!(variants.len(), 1);
    let variant = &variants[0];

    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 0);

    storage
        .register_movement(&movement(variant.id, MovementType::Entrada, 7))
        .await
        .unwrap();
    assert_eq!(storage.get_stock(variant.id).await.unwrap(), 7);
    assert_eq!(
        storage
            .list_movements(Some(product.id), None, None)
            .await
            .unwrap()
            .len(),
        1
    );

    storage.delete_product(product.id).await.unwrap();

    let not_found = storage.get_product(product.id).await.unwrap_err();
    assert!(matches!(not_found, StockError::NotFound(_)));

    let stock_gone = storage.get_stock(variant.id).await.unwrap_err();
    assert!(matches!(stock_gone, StockError::NotFound(_)));

    assert!(storage
        .list_movements(Some(product.id), None, None)
        .await
        .unwrap()
        .is_empty());
    assert!(storage.list_products().await.unwrap().is_empty());
}

#[tokio::test]
async fn dashboard_summary_aggregates_products_value_low_stock_and_recent_movements() {
    let storage = storage().await;

    let (product_a, variant_a) = create_with_default(&storage, "SKU-A", "Producto A", 1500).await;
    let (product_b, variant_b) = create_with_default(&storage, "SKU-B", "Producto B", 250).await;
    let (_product_c, _variant_c) = create_with_default(&storage, "SKU-C", "Producto C", 100).await;

    storage
        .register_movement(&movement(variant_a.id, MovementType::Entrada, 10))
        .await
        .unwrap();
    storage
        .register_movement(&movement(variant_b.id, MovementType::Entrada, 3))
        .await
        .unwrap();

    let summary = storage.dashboard_summary().await.unwrap();
    assert_eq!(summary.total_productos, 3);
    // 10 * 1500 + 3 * 250 + 0 * 100 = 15750
    assert_eq!(summary.valor_inventario_cents, 15750);
    // Producto B (3) and Producto C (0) are below threshold 5.
    assert_eq!(summary.productos_stock_bajo, 2);
    assert_eq!(summary.ultimos_movimientos.len(), 2);
    assert_eq!(summary.ultimos_movimientos[0].product_id, product_b.id);
    assert_eq!(summary.ultimos_movimientos[0].variant_id, variant_b.id);
    assert_eq!(summary.ultimos_movimientos[0].sku, "SKU-B");
    assert_eq!(summary.ultimos_movimientos[0].variant_label, "Único");
    assert_eq!(summary.ultimos_movimientos[1].product_id, product_a.id);
    assert!(summary.ultimos_movimientos[0].id > summary.ultimos_movimientos[1].id);

    let low_stock = storage.low_stock_items().await.unwrap();
    assert_eq!(low_stock.len(), 2);
    let quantities: Vec<i64> = low_stock.iter().map(|i| i.quantity).collect();
    assert_eq!(quantities, vec![0, 3]);
    assert!(low_stock.iter().any(|i| i.product_id == _product_c.id));
    assert!(low_stock.iter().any(|i| i.product_id == product_b.id));
}
