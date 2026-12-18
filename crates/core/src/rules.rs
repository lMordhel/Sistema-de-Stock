//! Pure business rules for catalogs and inventory.

use crate::dto::{
    NewCategory, NewProduct, NewVariant, UpdateCategory, UpdateProduct, UpdateVariant,
};
use crate::entities::MovementType;
use stock_common::{Result, StockError};

/// Global threshold below which a variant is considered low stock.
pub const LOW_STOCK_THRESHOLD: i64 = 5;

/// Default number of movements returned by `list_movements`.
pub const DEFAULT_MOVEMENTS_LIMIT: i64 = 100;

/// Number of most recent movements included in the dashboard summary.
pub const RECENT_MOVEMENTS_LIMIT: i64 = 10;

/// Validate a category name.
pub fn validate_category_name(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        return Err(StockError::Validation(
            "El nombre de la categoría no puede estar vacío".into(),
        ));
    }
    Ok(())
}

/// Validate a new category input.
pub fn validate_new_category(input: &NewCategory) -> Result<()> {
    validate_category_name(&input.name)
}

/// Validate an update category input.
pub fn validate_update_category(input: &UpdateCategory) -> Result<()> {
    validate_category_name(&input.name)
}

/// Trim an optional attribute, turning blank strings into `None`.
pub fn normalize_optional_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Derive the human-readable variant label from its `size` and `color`.
///
/// This is the only place that builds a variant label: non-empty parts are
/// joined with `" / "`, and a variant with neither attribute is `"Único"`.
pub fn derive_variant_label(size: Option<&str>, color: Option<&str>) -> String {
    let parts: Vec<&str> = [size, color]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        "Único".to_string()
    } else {
        parts.join(" / ")
    }
}

fn validate_variant_sku(sku: &str) -> Result<()> {
    if sku.trim().is_empty() {
        return Err(StockError::Validation(
            "El SKU de la variante no puede estar vacío".into(),
        ));
    }
    Ok(())
}

/// Validate a new variant input.
pub fn validate_new_variant(input: &NewVariant) -> Result<()> {
    validate_variant_sku(&input.sku)
}

/// Validate an update variant input.
pub fn validate_update_variant(input: &UpdateVariant) -> Result<()> {
    validate_variant_sku(&input.sku)
}

fn validate_product_fields(
    name: &str,
    unit: &str,
    purchase_price_cents: i64,
    sale_price_cents: i64,
) -> Result<()> {
    if name.trim().is_empty() {
        return Err(StockError::Validation(
            "El nombre del producto no puede estar vacío".into(),
        ));
    }
    if unit.trim().is_empty() {
        return Err(StockError::Validation(
            "La unidad no puede estar vacía".into(),
        ));
    }
    if purchase_price_cents < 0 {
        return Err(StockError::Validation(
            "El precio de compra no puede ser negativo".into(),
        ));
    }
    if sale_price_cents < 0 {
        return Err(StockError::Validation(
            "El precio de venta no puede ser negativo".into(),
        ));
    }
    Ok(())
}

/// Validate a new product input and its variants.
pub fn validate_new_product(input: &NewProduct) -> Result<()> {
    validate_product_fields(
        &input.name,
        &input.unit,
        input.purchase_price_cents,
        input.sale_price_cents,
    )?;
    let mut seen_skus = std::collections::HashSet::new();
    for variant in &input.variants {
        validate_new_variant(variant)?;
        let sku = variant.sku.trim();
        if !seen_skus.insert(sku) {
            return Err(StockError::Conflict(format!("SKU duplicado: {sku}")));
        }
    }
    Ok(())
}

/// Validate an update product input.
pub fn validate_update_product(input: &UpdateProduct) -> Result<()> {
    validate_product_fields(
        &input.name,
        &input.unit,
        input.purchase_price_cents,
        input.sale_price_cents,
    )
}

/// Apply a movement to the current stock and return the resulting stock.
///
/// This is a pure function: it validates the quantity rules and computes the
/// new stock without touching persistence.
pub fn apply_movement(
    product_id: i64,
    current_stock: i64,
    movement_type: MovementType,
    quantity: i64,
) -> Result<i64> {
    match movement_type {
        MovementType::Entrada | MovementType::Devolucion => {
            if quantity <= 0 {
                return Err(StockError::Validation(
                    "La cantidad debe ser mayor que cero".into(),
                ));
            }
            current_stock.checked_add(quantity).ok_or_else(|| {
                StockError::Validation("La cantidad excede el rango permitido".into())
            })
        }
        MovementType::Salida => {
            if quantity <= 0 {
                return Err(StockError::Validation(
                    "La cantidad debe ser mayor que cero".into(),
                ));
            }
            let new_stock = current_stock - quantity;
            if new_stock < 0 {
                return Err(StockError::InsufficientStock {
                    product_id,
                    available: current_stock,
                    requested: quantity,
                });
            }
            Ok(new_stock)
        }
        MovementType::Ajuste => {
            if quantity == 0 {
                return Err(StockError::Validation("El ajuste no puede ser cero".into()));
            }
            let new_stock = current_stock.checked_add(quantity).ok_or_else(|| {
                StockError::Validation("La cantidad excede el rango permitido".into())
            })?;
            if new_stock < 0 {
                return Err(StockError::InsufficientStock {
                    product_id,
                    available: current_stock,
                    requested: quantity.abs(),
                });
            }
            Ok(new_stock)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_label_joins_non_empty_parts_with_slash() {
        assert_eq!(derive_variant_label(None, None), "Único");
        assert_eq!(derive_variant_label(Some(""), Some("   ")), "Único");
        assert_eq!(derive_variant_label(Some(" S "), None), "S");
        assert_eq!(derive_variant_label(None, Some("Rojo")), "Rojo");
        assert_eq!(derive_variant_label(Some("S"), Some("Negro")), "S / Negro");
    }

    #[test]
    fn normalize_optional_text_trims_and_turns_blank_into_none() {
        assert_eq!(normalize_optional_text(None), None);
        assert_eq!(normalize_optional_text(Some("")), None);
        assert_eq!(normalize_optional_text(Some("   ")), None);
        assert_eq!(
            normalize_optional_text(Some(" Negro ")),
            Some("Negro".to_string())
        );
    }

    #[test]
    fn new_product_rejects_blank_variant_sku_and_duplicate_variant_skus() {
        let blank = NewProduct {
            name: "Camisa".into(),
            category_id: None,
            unit: "unit".into(),
            purchase_price_cents: 0,
            sale_price_cents: 100,
            image_path: None,
            variants: vec![NewVariant {
                size: Some("S".into()),
                color: None,
                sku: "   ".into(),
                barcode: None,
            }],
        };
        assert!(matches!(
            validate_new_product(&blank),
            Err(StockError::Validation(_))
        ));

        let duplicate = NewProduct {
            name: "Camisa".into(),
            category_id: None,
            unit: "unit".into(),
            purchase_price_cents: 0,
            sale_price_cents: 100,
            image_path: None,
            variants: vec![
                NewVariant {
                    size: Some("S".into()),
                    color: None,
                    sku: "CAM-1".into(),
                    barcode: None,
                },
                NewVariant {
                    size: Some("M".into()),
                    color: None,
                    sku: "CAM-1".into(),
                    barcode: None,
                },
            ],
        };
        assert!(matches!(
            validate_new_product(&duplicate),
            Err(StockError::Conflict(_))
        ));
    }
}
