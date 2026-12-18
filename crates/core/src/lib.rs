//! Domain layer for the Sistema de Stock application.
//!
//! Owns the business entities, validation rules and repository contracts.
//! Contains no persistence code (no SQLx).

pub use stock_common::{Result, StockError};

pub mod dto;
pub mod entities;
pub mod repositories;
pub mod rules;

pub use dto::{NewCategory, NewMovement, NewProduct, UpdateCategory, UpdateProduct};
pub use entities::{
    Category, DashboardSummary, LowStockItem, MovementType, Product, ProductWithStock,
    StockMovement,
};
pub use repositories::{
    CategoryRepository, DashboardRepository, InventoryRepository, ProductRepository,
};
pub use rules::{
    apply_movement, validate_category_name, validate_new_category, validate_new_product,
    validate_update_category, validate_update_product, DEFAULT_MOVEMENTS_LIMIT,
    LOW_STOCK_THRESHOLD, RECENT_MOVEMENTS_LIMIT,
};
