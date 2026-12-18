use stock_common::StockError;
use stock_core::{
    DashboardRepository, InventoryRepository, MovementType, NewMovement, NewProduct, NewVariant,
    Product, ProductRepository, ProductVariant, UpdateVariant,
};
use stock_storage::SqliteStorage;

async fn storage() -> SqliteStorage {
    SqliteStorage::in_memory().await.expect("in-memory storage")
}

fn product_with_variants(
    name: &str,
    sale_price_cents: i64,
    variants: Vec<NewVariant>,
) -> NewProduct {
    NewProduct {
        name: name.into(),
        category_id: None,
        unit: "unit".into(),
        purchase_price_cents: 100,
        sale_price_cents,
        image_path: None,
        variants,
    }
}

fn variant(size: Option<&str>, color: Option<&str>, sku: &str) -> NewVariant {
    NewVariant {
        size: size.map(Into::into),
        color: color.map(Into::into),
        sku: sku.into(),
        barcode: None,
    }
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

async fn create_camisa(storage: &SqliteStorage) -> (Product, Vec<ProductVariant>) {
    let product = storage
        .create_product(&product_with_variants(
            "Camisa Oxford",
            1000,
            vec![
                variant(Some("S"), None, "CAM-S"),
                variant(Some("M"), None, "CAM-M"),
                variant(Some("L"), None, "CAM-L"),
            ],
        ))
        .await
        .unwrap();
    let variants = storage.list_variants(product.id).await.unwrap();
    (product, variants)
}

#[tokio::test]
async fn product_without_size_or_color_creates_single_default_variant() {
    let storage = storage().await;
    let product = storage
        .create_product(&product_with_variants(
            "Gorra",
            500,
            vec![NewVariant {
                size: None,
                color: None,
                sku: "GORRA-1".into(),
                barcode: Some("123456".into()),
            }],
        ))
        .await
        .unwrap();

    let variants = storage.list_variants(product.id).await.unwrap();
    assert_eq!(variants.len(), 1);
    let v = &variants[0];
    assert_eq!(v.label, "Único");
    assert_eq!(v.sku, "GORRA-1");
    assert_eq!(v.barcode.as_deref(), Some("123456"));
    assert_eq!(v.size, None);
    assert_eq!(v.color, None);
    assert!(v.is_default);

    let stocked = storage
        .list_variants_with_stock(Some(product.id))
        .await
        .unwrap();
    assert_eq!(stocked.len(), 1);
    assert_eq!(stocked[0].stock_quantity, 0);
    assert_eq!(stocked[0].variant.label, "Único");
}

#[tokio::test]
async fn product_with_no_variants_gets_generated_default_unico_variant() {
    let storage = storage().await;
    let product = storage
        .create_product(&product_with_variants(
            "Producto sin variantes",
            500,
            vec![],
        ))
        .await
        .unwrap();

    let variants = storage.list_variants(product.id).await.unwrap();
    assert_eq!(variants.len(), 1);
    let v = &variants[0];
    assert_eq!(v.label, "Único");
    assert!(v.is_default);
    assert!(!v.sku.trim().is_empty());
    assert_eq!(storage.get_stock(v.id).await.unwrap(), 0);
}

#[tokio::test]
async fn product_with_sized_variants_derives_labels_and_marks_one_default() {
    let storage = storage().await;
    let (product, variants) = create_camisa(&storage).await;

    assert_eq!(product.name, "Camisa Oxford");
    assert_eq!(
        variants
            .iter()
            .map(|v| (v.label.as_str(), v.sku.as_str()))
            .collect::<Vec<_>>(),
        vec![("S", "CAM-S"), ("M", "CAM-M"), ("L", "CAM-L")]
    );
    assert_eq!(variants.iter().filter(|v| v.is_default).count(), 1);
    for v in &variants {
        assert_eq!(storage.get_stock(v.id).await.unwrap(), 0);
    }

    let colored = storage
        .create_product(&product_with_variants(
            "Remera",
            800,
            vec![variant(Some("S"), Some("Negro"), "REM-S-NEGRO")],
        ))
        .await
        .unwrap();
    let colored_variants = storage.list_variants(colored.id).await.unwrap();
    assert_eq!(colored_variants[0].label, "S / Negro");
    assert_eq!(colored_variants[0].size.as_deref(), Some("S"));
    assert_eq!(colored_variants[0].color.as_deref(), Some("Negro"));
}

#[tokio::test]
async fn duplicate_sku_between_variants_is_conflict_and_leaves_no_partial_product() {
    let storage = storage().await;

    let err = storage
        .create_product(&product_with_variants(
            "Duplicada",
            100,
            vec![
                variant(Some("S"), None, "DUP-1"),
                variant(Some("M"), None, "DUP-1"),
            ],
        ))
        .await
        .unwrap_err();
    assert!(matches!(err, StockError::Conflict(_)));
    assert!(storage.list_products().await.unwrap().is_empty());

    let product = storage
        .create_product(&product_with_variants(
            "Original",
            100,
            vec![variant(None, None, "UNICO-1")],
        ))
        .await
        .unwrap();
    let _ = product;

    let err = storage
        .create_product(&product_with_variants(
            "Otra",
            100,
            vec![variant(None, None, "UNICO-1")],
        ))
        .await
        .unwrap_err();
    assert!(matches!(err, StockError::Conflict(_)));
    assert_eq!(storage.list_products().await.unwrap().len(), 1);

    let (camisa, _) = create_camisa(&storage).await;
    let err = storage
        .add_variant(camisa.id, &variant(Some("XL"), None, "CAM-S"))
        .await
        .unwrap_err();
    assert!(matches!(err, StockError::Conflict(_)));
    assert_eq!(storage.list_variants(camisa.id).await.unwrap().len(), 3);
}

#[tokio::test]
async fn stock_rules_apply_per_variant_without_affecting_siblings() {
    let storage = storage().await;
    let (product, variants) = create_camisa(&storage).await;
    let s = &variants[0];
    let m = &variants[1];
    let l = &variants[2];

    storage
        .register_movement(&movement(s.id, MovementType::Entrada, 3))
        .await
        .unwrap();
    storage
        .register_movement(&movement(l.id, MovementType::Entrada, 5))
        .await
        .unwrap();
    storage
        .register_movement(&movement(s.id, MovementType::Salida, 1))
        .await
        .unwrap();

    assert_eq!(storage.get_stock(s.id).await.unwrap(), 2);
    assert_eq!(storage.get_stock(m.id).await.unwrap(), 0);
    assert_eq!(storage.get_stock(l.id).await.unwrap(), 5);

    let err = storage
        .register_movement(&movement(m.id, MovementType::Salida, 1))
        .await
        .unwrap_err();
    assert_eq!(
        err,
        StockError::InsufficientStock {
            product_id: m.id,
            available: 0,
            requested: 1,
        }
    );
    assert_eq!(storage.get_stock(s.id).await.unwrap(), 2);
    assert_eq!(storage.get_stock(m.id).await.unwrap(), 0);
    assert_eq!(storage.get_stock(l.id).await.unwrap(), 5);
    assert_eq!(
        storage
            .list_movements(Some(product.id), None, None)
            .await
            .unwrap()
            .len(),
        3
    );

    storage
        .register_movement(&movement(s.id, MovementType::Ajuste, 1))
        .await
        .unwrap();
    assert_eq!(storage.get_stock(s.id).await.unwrap(), 3);
    assert_eq!(storage.get_stock(m.id).await.unwrap(), 0);
    assert_eq!(storage.get_stock(l.id).await.unwrap(), 5);

    let variants_movements = storage
        .list_movements(None, Some(l.id), None)
        .await
        .unwrap();
    assert_eq!(variants_movements.len(), 1);
    assert_eq!(variants_movements[0].variant_id, l.id);
    assert_eq!(variants_movements[0].variant_label, "L");
}

#[tokio::test]
async fn add_and_update_variant_normalize_fields_and_derive_label() {
    let storage = storage().await;
    let (product, variants) = create_camisa(&storage).await;

    let added = storage
        .add_variant(
            product.id,
            &variant(Some(" XL "), Some(" Azul "), " CAM-XL "),
        )
        .await
        .unwrap();
    assert_eq!(added.label, "XL / Azul");
    assert_eq!(added.size.as_deref(), Some("XL"));
    assert_eq!(added.color.as_deref(), Some("Azul"));
    assert_eq!(added.sku, "CAM-XL");
    assert!(!added.is_default);
    assert_eq!(storage.get_stock(added.id).await.unwrap(), 0);

    let updated = storage
        .update_variant(
            variants[0].id,
            &UpdateVariant {
                size: Some(" M ".into()),
                color: Some("   ".into()),
                sku: " CAM-S".into(),
                barcode: Some("999".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.label, "M");
    assert_eq!(updated.size.as_deref(), Some("M"));
    assert_eq!(updated.color, None);
    assert_eq!(updated.sku, "CAM-S");
    assert_eq!(updated.barcode.as_deref(), Some("999"));
    assert_eq!(updated.is_default, variants[0].is_default);

    let err = storage
        .update_variant(
            variants[1].id,
            &UpdateVariant {
                size: Some("M".into()),
                color: None,
                sku: "CAM-S".into(),
                barcode: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(err, StockError::Conflict(_)));

    let missing = storage
        .update_variant(
            999_999,
            &UpdateVariant {
                size: None,
                color: None,
                sku: "NOPE".into(),
                barcode: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(missing, StockError::NotFound(_)));
}

#[tokio::test]
async fn cannot_delete_last_variant_and_deleting_variant_cascades_stock_and_movements() {
    let storage = storage().await;
    let (product, variants) = create_camisa(&storage).await;
    let s = &variants[0];
    let m = &variants[1];
    let l = &variants[2];

    storage
        .register_movement(&movement(s.id, MovementType::Entrada, 4))
        .await
        .unwrap();
    storage
        .register_movement(&movement(m.id, MovementType::Entrada, 2))
        .await
        .unwrap();

    storage.delete_variant(s.id).await.unwrap();
    let remaining = storage.list_variants(product.id).await.unwrap();
    assert_eq!(
        remaining.iter().map(|v| v.id).collect::<Vec<_>>(),
        vec![m.id, l.id]
    );
    assert_eq!(
        storage
            .list_movements(None, Some(s.id), None)
            .await
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        storage
            .list_movements(Some(product.id), None, None)
            .await
            .unwrap()
            .len(),
        1
    );
    let err = storage.get_stock(s.id).await.unwrap_err();
    assert!(matches!(err, StockError::NotFound(_)));

    storage.delete_variant(m.id).await.unwrap();
    let err = storage.delete_variant(l.id).await.unwrap_err();
    assert!(matches!(err, StockError::Validation(_)));
    assert_eq!(storage.list_variants(product.id).await.unwrap().len(), 1);
    assert_eq!(storage.get_stock(l.id).await.unwrap(), 0);

    let err = storage.delete_variant(999_999).await.unwrap_err();
    assert!(matches!(err, StockError::NotFound(_)));
}

#[tokio::test]
async fn camisa_has_independent_stock_per_size_and_dashboard_counts_variants() {
    let storage = storage().await;
    let (_product, variants) = create_camisa(&storage).await;
    let s = &variants[0];
    let m = &variants[1];
    let l = &variants[2];

    storage
        .register_movement(&movement(s.id, MovementType::Entrada, 3))
        .await
        .unwrap();
    storage
        .register_movement(&movement(l.id, MovementType::Entrada, 5))
        .await
        .unwrap();

    let listed = storage.list_variants_with_stock(None).await.unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|v| (v.variant.label.as_str(), v.stock_quantity))
            .collect::<Vec<_>>(),
        vec![("S", 3), ("M", 0), ("L", 5)]
    );

    let low_stock = storage.low_stock_items().await.unwrap();
    assert_eq!(
        low_stock
            .iter()
            .map(|i| (
                i.variant_id,
                i.product_name.as_str(),
                i.sku.as_str(),
                i.label.as_str(),
                i.quantity,
            ))
            .collect::<Vec<_>>(),
        vec![
            (m.id, "Camisa Oxford", "CAM-M", "M", 0),
            (s.id, "Camisa Oxford", "CAM-S", "S", 3),
        ]
    );

    let summary = storage.dashboard_summary().await.unwrap();
    assert_eq!(summary.total_productos, 1);
    // (3 + 0 + 5) * 1000 = 8000
    assert_eq!(summary.valor_inventario_cents, 8000);
    // S (3) and M (0) below threshold; L (5) is not.
    assert_eq!(summary.productos_stock_bajo, 2);
    assert_eq!(summary.ultimos_movimientos.len(), 2);
    assert_eq!(summary.ultimos_movimientos[0].variant_id, l.id);
    assert_eq!(summary.ultimos_movimientos[0].variant_label, "L");
    assert_eq!(summary.ultimos_movimientos[1].variant_id, s.id);
    assert_eq!(summary.ultimos_movimientos[1].variant_label, "S");
}

#[tokio::test]
async fn invalid_variant_sku_or_product_fields_fail_with_validation_and_no_partial_rows() {
    let storage = storage().await;

    for bad in [
        product_with_variants("Vacío", 100, vec![variant(Some("S"), None, "")]),
        product_with_variants("Vacío", 100, vec![variant(Some("S"), None, "   ")]),
        product_with_variants("", 100, vec![variant(None, None, "OK-1")]),
        {
            let mut p = product_with_variants("Unidad", 100, vec![variant(None, None, "OK-2")]);
            p.unit = "  ".into();
            p
        },
        product_with_variants("Precio", -1, vec![variant(None, None, "OK-3")]),
    ] {
        let err = storage.create_product(&bad).await.unwrap_err();
        assert!(matches!(err, StockError::Validation(_)), "got {err:?}");
    }
    assert!(storage.list_products().await.unwrap().is_empty());
    assert!(storage
        .list_variants_with_stock(None)
        .await
        .unwrap()
        .is_empty());

    let product = storage
        .create_product(&product_with_variants(
            "Agregar",
            100,
            vec![variant(None, None, "ADD-1")],
        ))
        .await
        .unwrap();
    let err = storage
        .add_variant(product.id, &variant(Some("S"), None, "  "))
        .await
        .unwrap_err();
    assert!(matches!(err, StockError::Validation(_)));
    assert_eq!(storage.list_variants(product.id).await.unwrap().len(), 1);
}
