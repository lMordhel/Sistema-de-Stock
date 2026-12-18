//! Repository traits that decouple the domain from the persistence backend.

use async_trait::async_trait;

use crate::dto::{
    NewCategory, NewMovement, NewProduct, NewVariant, UpdateCategory, UpdateProduct, UpdateVariant,
};
use crate::entities::{
    Category, DashboardSummary, LowStockItem, Product, ProductVariant, StockMovement,
    VariantWithStock,
};
use stock_common::Result;

#[async_trait]
pub trait CategoryRepository: Send + Sync {
    async fn list_categories(&self) -> Result<Vec<Category>>;
    async fn get_category(&self, id: i64) -> Result<Category>;
    async fn create_category(&self, input: &NewCategory) -> Result<Category>;
    async fn update_category(&self, id: i64, input: &UpdateCategory) -> Result<Category>;
    async fn delete_category(&self, id: i64) -> Result<()>;
}

#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn list_products(&self) -> Result<Vec<Product>>;
    async fn get_product(&self, id: i64) -> Result<Product>;
    async fn create_product(&self, input: &NewProduct) -> Result<Product>;
    async fn update_product(&self, id: i64, input: &UpdateProduct) -> Result<Product>;
    async fn delete_product(&self, id: i64) -> Result<()>;
    async fn list_variants(&self, product_id: i64) -> Result<Vec<ProductVariant>>;
    async fn add_variant(&self, product_id: i64, input: &NewVariant) -> Result<ProductVariant>;
    async fn update_variant(&self, id: i64, input: &UpdateVariant) -> Result<ProductVariant>;
    async fn delete_variant(&self, id: i64) -> Result<()>;
}

#[async_trait]
pub trait InventoryRepository: Send + Sync {
    async fn register_movement(&self, input: &NewMovement) -> Result<StockMovement>;
    async fn list_movements(
        &self,
        product_id: Option<i64>,
        variant_id: Option<i64>,
        limit: Option<i64>,
    ) -> Result<Vec<StockMovement>>;
    async fn list_variants_with_stock(
        &self,
        product_id: Option<i64>,
    ) -> Result<Vec<VariantWithStock>>;
    async fn get_stock(&self, variant_id: i64) -> Result<i64>;
    async fn low_stock_items(&self) -> Result<Vec<LowStockItem>>;
}

#[async_trait]
pub trait DashboardRepository: Send + Sync {
    async fn dashboard_summary(&self) -> Result<DashboardSummary>;
}
