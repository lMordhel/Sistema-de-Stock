//! Pure business rules for catalogs and inventory.

use crate::dto::{NewCategory, NewProduct, UpdateCategory, UpdateProduct};
use crate::entities::MovementType;
use stock_common::{Result, StockError};

/// Global threshold below which a product is considered low stock.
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

fn validate_product_fields(
    sku: &str,
    name: &str,
    unit: &str,
    purchase_price_cents: i64,
    sale_price_cents: i64,
) -> Result<()> {
    if sku.trim().is_empty() {
        return Err(StockError::Validation("El SKU no puede estar vacío".into()));
    }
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

/// Validate a new product input.
pub fn validate_new_product(input: &NewProduct) -> Result<()> {
    validate_product_fields(
        &input.sku,
        &input.name,
        &input.unit,
        input.purchase_price_cents,
        input.sale_price_cents,
    )
}

/// Validate an update product input.
pub fn validate_update_product(input: &UpdateProduct) -> Result<()> {
    validate_product_fields(
        &input.sku,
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
