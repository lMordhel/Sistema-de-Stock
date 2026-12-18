//! Input DTOs accepted by repository operations and Tauri commands.

use crate::entities::MovementType;
use serde::{Deserialize, Serialize};

/// Input to create a category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewCategory {
    pub name: String,
    pub description: Option<String>,
}

/// Input to update a category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCategory {
    pub name: String,
    pub description: Option<String>,
}

/// Input to create a product variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewVariant {
    pub size: Option<String>,
    pub color: Option<String>,
    pub sku: String,
    pub barcode: Option<String>,
}

/// Input to update a product variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateVariant {
    pub size: Option<String>,
    pub color: Option<String>,
    pub sku: String,
    pub barcode: Option<String>,
}

/// Input to create a product, optionally with its initial variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewProduct {
    pub name: String,
    pub category_id: Option<i64>,
    pub unit: String,
    pub purchase_price_cents: i64,
    pub sale_price_cents: i64,
    pub image_path: Option<String>,
    #[serde(default)]
    pub variants: Vec<NewVariant>,
}

/// Input to update a product. Variants are managed with their own commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateProduct {
    pub name: String,
    pub category_id: Option<i64>,
    pub unit: String,
    pub purchase_price_cents: i64,
    pub sale_price_cents: i64,
    pub image_path: Option<String>,
}

/// Input to register a stock movement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMovement {
    pub variant_id: i64,
    pub movement_type: MovementType,
    pub quantity: i64,
    pub reference: Option<String>,
    pub note: Option<String>,
}
