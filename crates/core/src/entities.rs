//! Domain entities returned by the persistence layer.

use serde::{Deserialize, Serialize};

/// Product category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
}

/// Kind of stock movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MovementType {
    Entrada,
    Salida,
    Ajuste,
    Devolucion,
}

impl MovementType {
    /// Canonical name stored in the database.
    pub const fn as_str(self) -> &'static str {
        match self {
            MovementType::Entrada => "entrada",
            MovementType::Salida => "salida",
            MovementType::Ajuste => "ajuste",
            MovementType::Devolucion => "devolucion",
        }
    }

    /// Parse a canonical database name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "entrada" => Some(MovementType::Entrada),
            "salida" => Some(MovementType::Salida),
            "ajuste" => Some(MovementType::Ajuste),
            "devolucion" => Some(MovementType::Devolucion),
            _ => None,
        }
    }
}

/// Product entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub category_id: Option<i64>,
    pub unit: String,
    pub purchase_price_cents: i64,
    pub sale_price_cents: i64,
    pub image_path: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Product variant: the thing that is counted, scanned and has a SKU.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductVariant {
    pub id: i64,
    pub product_id: i64,
    pub size: Option<String>,
    pub color: Option<String>,
    pub sku: String,
    pub barcode: Option<String>,
    pub label: String,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Stock movement entity enriched with the variant and product it belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockMovement {
    pub id: i64,
    pub variant_id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub sku: String,
    pub variant_label: String,
    pub movement_type: MovementType,
    pub quantity: i64,
    pub reference: Option<String>,
    pub note: Option<String>,
    pub created_at: String,
}

/// Product variant whose stock is below the global threshold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LowStockItem {
    pub variant_id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub sku: String,
    pub size: Option<String>,
    pub color: Option<String>,
    pub label: String,
    pub quantity: i64,
}

/// A product variant together with its current stock quantity.
///
/// Serializes flat: the variant fields and `stock_quantity` share one JSON
/// object. A variant without a row in `stock` reports `0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantWithStock {
    #[serde(flatten)]
    pub variant: ProductVariant,
    pub stock_quantity: i64,
}

/// Aggregated dashboard information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub total_productos: i64,
    pub valor_inventario_cents: i64,
    pub productos_stock_bajo: i64,
    pub ultimos_movimientos: Vec<StockMovement>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_variant() -> ProductVariant {
        ProductVariant {
            id: 3,
            product_id: 1,
            size: Some("S".into()),
            color: Some("Negro".into()),
            sku: "SKU-1-S".into(),
            barcode: None,
            label: "S / Negro".into(),
            is_default: false,
            created_at: "2026-01-01 00:00:00".into(),
            updated_at: "2026-01-01 00:00:00".into(),
        }
    }

    #[test]
    fn variant_with_stock_serializes_flat() {
        let item = VariantWithStock {
            variant: sample_variant(),
            stock_quantity: 7,
        };

        let value = serde_json::to_value(&item).unwrap();
        let object = value.as_object().unwrap();

        assert!(!object.contains_key("variant"));
        assert_eq!(object["id"], serde_json::json!(3));
        assert_eq!(object["product_id"], serde_json::json!(1));
        assert_eq!(object["sku"], serde_json::json!("SKU-1-S"));
        assert_eq!(object["label"], serde_json::json!("S / Negro"));
        assert_eq!(object["is_default"], serde_json::json!(false));
        assert_eq!(object["stock_quantity"], serde_json::json!(7));
    }
}
