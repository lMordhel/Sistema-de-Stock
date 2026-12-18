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
    pub sku: String,
    pub barcode: Option<String>,
    pub name: String,
    pub category_id: Option<i64>,
    pub unit: String,
    pub purchase_price_cents: i64,
    pub sale_price_cents: i64,
    pub image_path: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Stock movement entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockMovement {
    pub id: i64,
    pub product_id: i64,
    pub movement_type: MovementType,
    pub quantity: i64,
    pub reference: Option<String>,
    pub note: Option<String>,
    pub created_at: String,
}

/// Product whose stock is below the global threshold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LowStockItem {
    pub product_id: i64,
    pub sku: String,
    pub name: String,
    pub quantity: i64,
}

/// A product together with its current stock quantity.
///
/// `stock_quantity` is the quantity available right now. A product without a
/// row in `stock` reports `0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductWithStock {
    #[serde(flatten)]
    pub product: Product,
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

    fn sample_product() -> Product {
        Product {
            id: 1,
            sku: "SKU-1".into(),
            barcode: None,
            name: "Agua".into(),
            category_id: None,
            unit: "unit".into(),
            purchase_price_cents: 100,
            sale_price_cents: 200,
            image_path: None,
            created_at: "2026-01-01 00:00:00".into(),
            updated_at: "2026-01-01 00:00:00".into(),
        }
    }

    #[test]
    fn product_with_stock_serializes_flat() {
        let item = ProductWithStock {
            product: sample_product(),
            stock_quantity: 7,
        };

        let value = serde_json::to_value(&item).unwrap();
        let object = value.as_object().unwrap();

        assert!(!object.contains_key("product"));
        assert_eq!(object["id"], serde_json::json!(1));
        assert_eq!(object["sku"], serde_json::json!("SKU-1"));
        assert_eq!(object["name"], serde_json::json!("Agua"));
        assert_eq!(object["sale_price_cents"], serde_json::json!(200));
        assert_eq!(object["stock_quantity"], serde_json::json!(7));
    }
}
