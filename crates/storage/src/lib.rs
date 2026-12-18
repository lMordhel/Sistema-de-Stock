//! Persistence layer for the Sistema de Stock application.
//!
//! Built on SQLx with SQLite in v1 (migrable a PostgreSQL en la fase de API).
//! SQL migrations live in the `migrations/` directory.

pub use sqlx;

use std::path::Path;

use async_trait::async_trait;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};
use stock_common::{Result, StockError};
use stock_core::{
    apply_movement, derive_variant_label, normalize_optional_text, validate_new_category,
    validate_new_product, validate_new_variant, validate_update_category, validate_update_product,
    validate_update_variant, Category, CategoryRepository, DashboardRepository, DashboardSummary,
    InventoryRepository, LowStockItem, MovementType, NewCategory, NewMovement, NewProduct,
    NewVariant, Product, ProductRepository, ProductVariant, StockMovement, UpdateCategory,
    UpdateProduct, UpdateVariant, VariantWithStock, DEFAULT_MOVEMENTS_LIMIT, LOW_STOCK_THRESHOLD,
    RECENT_MOVEMENTS_LIMIT,
};

/// SQL migrations for the database schema.
pub mod migrations {
    /// Location of the SQL migration files within this crate.
    pub const DIR: &str = "migrations";
}

/// Apply all pending SQL migrations to the given pool.
pub async fn run_migrations(pool: &SqlitePool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|e| StockError::Database(e.to_string()))
}

/// SQLite-backed storage implementing the domain repository traits.
#[derive(Debug, Clone)]
pub struct SqliteStorage {
    pool: SqlitePool,
}

impl SqliteStorage {
    /// Open an in-memory database (for tests) and apply migrations.
    pub async fn in_memory() -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .in_memory(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .map_err(|e| StockError::Database(e.to_string()))?;
        run_migrations(&pool).await?;
        Ok(Self { pool })
    }

    /// Open a file-backed database (for the desktop app) and apply migrations.
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path.as_ref())
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|e| StockError::Database(e.to_string()))?;
        run_migrations(&pool).await?;
        Ok(Self { pool })
    }

    /// Wrap an existing pool after applying migrations.
    pub async fn from_pool(pool: SqlitePool) -> Result<Self> {
        run_migrations(&pool).await?;
        Ok(Self { pool })
    }

    /// Access the underlying connection pool.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    async fn fetch_variant(&self, id: i64) -> Result<ProductVariant> {
        let query = format!("{VARIANT_SELECT} WHERE id = ?");
        let row = sqlx::query_as::<_, ProductVariantRow>(&query)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?
            .ok_or_else(|| StockError::NotFound(format!("variante {id}")))?;
        Ok(ProductVariant::from(row))
    }
}

fn map_db_error(err: sqlx::Error) -> StockError {
    if let sqlx::Error::Database(db_err) = &err {
        if db_err.is_unique_violation() {
            return StockError::Conflict(db_err.message().to_string());
        }
        if db_err.is_foreign_key_violation() {
            return StockError::Validation(db_err.message().to_string());
        }
    }
    StockError::Database(err.to_string())
}

#[derive(Debug, FromRow)]
struct CategoryRow {
    id: i64,
    name: String,
    description: Option<String>,
}

impl From<CategoryRow> for Category {
    fn from(row: CategoryRow) -> Self {
        Category {
            id: row.id,
            name: row.name,
            description: row.description,
        }
    }
}

#[derive(Debug, FromRow)]
struct ProductRow {
    id: i64,
    name: String,
    category_id: Option<i64>,
    unit: String,
    purchase_price_cents: i64,
    sale_price_cents: i64,
    image_path: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<ProductRow> for Product {
    fn from(row: ProductRow) -> Self {
        Product {
            id: row.id,
            name: row.name,
            category_id: row.category_id,
            unit: row.unit,
            purchase_price_cents: row.purchase_price_cents,
            sale_price_cents: row.sale_price_cents,
            image_path: row.image_path,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct ProductVariantRow {
    id: i64,
    product_id: i64,
    size: Option<String>,
    color: Option<String>,
    sku: String,
    barcode: Option<String>,
    label: String,
    is_default: i64,
    created_at: String,
    updated_at: String,
}

impl From<ProductVariantRow> for ProductVariant {
    fn from(row: ProductVariantRow) -> Self {
        ProductVariant {
            id: row.id,
            product_id: row.product_id,
            size: row.size,
            color: row.color,
            sku: row.sku,
            barcode: row.barcode,
            label: row.label,
            is_default: row.is_default != 0,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, FromRow)]
struct VariantWithStockRow {
    #[sqlx(flatten)]
    variant: ProductVariantRow,
    stock_quantity: i64,
}

impl From<VariantWithStockRow> for VariantWithStock {
    fn from(row: VariantWithStockRow) -> Self {
        VariantWithStock {
            variant: ProductVariant::from(row.variant),
            stock_quantity: row.stock_quantity,
        }
    }
}

#[derive(Debug, FromRow)]
struct MovementRow {
    id: i64,
    variant_id: i64,
    product_id: i64,
    product_name: String,
    sku: String,
    variant_label: String,
    movement_type: String,
    quantity: i64,
    reference: Option<String>,
    note: Option<String>,
    created_at: String,
}

impl TryFrom<MovementRow> for StockMovement {
    type Error = StockError;

    fn try_from(row: MovementRow) -> std::result::Result<Self, Self::Error> {
        let movement_type = MovementType::parse(&row.movement_type).ok_or_else(|| {
            StockError::Database(format!(
                "Tipo de movimiento inválido en base de datos: {}",
                row.movement_type
            ))
        })?;
        Ok(StockMovement {
            id: row.id,
            variant_id: row.variant_id,
            product_id: row.product_id,
            product_name: row.product_name,
            sku: row.sku,
            variant_label: row.variant_label,
            movement_type,
            quantity: row.quantity,
            reference: row.reference,
            note: row.note,
            created_at: row.created_at,
        })
    }
}

const PRODUCT_SELECT: &str = "SELECT id, name, category_id, unit, purchase_price_cents, \
     sale_price_cents, image_path, created_at, updated_at FROM products";

const VARIANT_SELECT: &str = "SELECT id, product_id, size, color, sku, barcode, label, \
     is_default, created_at, updated_at FROM product_variants";

const VARIANT_WITH_STOCK_SELECT: &str = "SELECT v.id, v.product_id, v.size, v.color, v.sku, \
     v.barcode, v.label, v.is_default, v.created_at, v.updated_at, \
     COALESCE(s.quantity, 0) AS stock_quantity \
     FROM product_variants v LEFT JOIN stock s ON s.variant_id = v.id";

const MOVEMENT_SELECT: &str = "SELECT m.id, m.variant_id, v.product_id, p.name AS product_name, \
     v.sku, v.label AS variant_label, m.movement_type, m.quantity, m.reference, m.note, \
     m.created_at FROM stock_movements m \
     JOIN product_variants v ON v.id = m.variant_id \
     JOIN products p ON p.id = v.product_id";

#[async_trait]
impl CategoryRepository for SqliteStorage {
    async fn list_categories(&self) -> Result<Vec<Category>> {
        let rows = sqlx::query_as::<_, CategoryRow>(
            "SELECT id, name, description FROM categories ORDER BY id ASC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(Category::from).collect())
    }

    async fn get_category(&self, id: i64) -> Result<Category> {
        let row = sqlx::query_as::<_, CategoryRow>(
            "SELECT id, name, description FROM categories WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| StockError::NotFound(format!("categoría {id}")))?;
        Ok(Category::from(row))
    }

    async fn create_category(&self, input: &NewCategory) -> Result<Category> {
        validate_new_category(input)?;
        let result = sqlx::query("INSERT INTO categories (name, description) VALUES (?, ?)")
            .bind(&input.name)
            .bind(&input.description)
            .execute(&self.pool)
            .await
            .map_err(map_db_error)?;
        self.get_category(result.last_insert_rowid()).await
    }

    async fn update_category(&self, id: i64, input: &UpdateCategory) -> Result<Category> {
        validate_update_category(input)?;
        let result = sqlx::query("UPDATE categories SET name = ?, description = ? WHERE id = ?")
            .bind(&input.name)
            .bind(&input.description)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(StockError::NotFound(format!("categoría {id}")));
        }
        self.get_category(id).await
    }

    async fn delete_category(&self, id: i64) -> Result<()> {
        let result = sqlx::query("DELETE FROM categories WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(StockError::NotFound(format!("categoría {id}")));
        }
        Ok(())
    }
}

#[async_trait]
impl ProductRepository for SqliteStorage {
    async fn list_products(&self) -> Result<Vec<Product>> {
        let query = format!("{PRODUCT_SELECT} ORDER BY id ASC");
        let rows = sqlx::query_as::<_, ProductRow>(&query)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(Product::from).collect())
    }

    async fn get_product(&self, id: i64) -> Result<Product> {
        let query = format!("{PRODUCT_SELECT} WHERE id = ?");
        let row = sqlx::query_as::<_, ProductRow>(&query)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?
            .ok_or_else(|| StockError::NotFound(format!("producto {id}")))?;
        Ok(Product::from(row))
    }

    async fn create_product(&self, input: &NewProduct) -> Result<Product> {
        validate_new_product(input)?;
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        let result = sqlx::query(
            "INSERT INTO products \
             (name, category_id, unit, purchase_price_cents, sale_price_cents, image_path) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&input.name)
        .bind(input.category_id)
        .bind(&input.unit)
        .bind(input.purchase_price_cents)
        .bind(input.sale_price_cents)
        .bind(&input.image_path)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let product_id = result.last_insert_rowid();

        let source_variants = if input.variants.is_empty() {
            vec![NewVariant {
                size: None,
                color: None,
                sku: format!("UNICO-{product_id}"),
                barcode: None,
            }]
        } else {
            input.variants.clone()
        };

        let default_index = source_variants
            .iter()
            .position(|variant| {
                normalize_optional_text(variant.size.as_deref()).is_none()
                    && normalize_optional_text(variant.color.as_deref()).is_none()
            })
            .unwrap_or(0);

        for (index, variant) in source_variants.iter().enumerate() {
            let size = normalize_optional_text(variant.size.as_deref());
            let color = normalize_optional_text(variant.color.as_deref());
            let label = derive_variant_label(size.as_deref(), color.as_deref());
            let sku = variant.sku.trim();
            let is_default = if index == default_index { 1 } else { 0 };

            let variant_result = sqlx::query(
                "INSERT INTO product_variants \
                 (product_id, size, color, sku, barcode, label, is_default) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(product_id)
            .bind(&size)
            .bind(&color)
            .bind(sku)
            .bind(&variant.barcode)
            .bind(&label)
            .bind(is_default)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
            let variant_id = variant_result.last_insert_rowid();

            sqlx::query("INSERT INTO stock (variant_id, quantity) VALUES (?, 0)")
                .bind(variant_id)
                .execute(&mut *tx)
                .await
                .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        self.get_product(product_id).await
    }

    async fn update_product(&self, id: i64, input: &UpdateProduct) -> Result<Product> {
        validate_update_product(input)?;
        let result = sqlx::query(
            "UPDATE products SET name = ?, category_id = ?, unit = ?, \
             purchase_price_cents = ?, sale_price_cents = ?, image_path = ?, \
             updated_at = datetime('now') WHERE id = ?",
        )
        .bind(&input.name)
        .bind(input.category_id)
        .bind(&input.unit)
        .bind(input.purchase_price_cents)
        .bind(input.sale_price_cents)
        .bind(&input.image_path)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(StockError::NotFound(format!("producto {id}")));
        }
        self.get_product(id).await
    }

    async fn delete_product(&self, id: i64) -> Result<()> {
        let result = sqlx::query("DELETE FROM products WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(StockError::NotFound(format!("producto {id}")));
        }
        Ok(())
    }

    async fn list_variants(&self, product_id: i64) -> Result<Vec<ProductVariant>> {
        let exists = sqlx::query_scalar::<_, i64>("SELECT id FROM products WHERE id = ?")
            .bind(product_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_error)?;
        if exists.is_none() {
            return Err(StockError::NotFound(format!("producto {product_id}")));
        }
        let query = format!("{VARIANT_SELECT} WHERE product_id = ? ORDER BY id ASC");
        let rows = sqlx::query_as::<_, ProductVariantRow>(&query)
            .bind(product_id)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ProductVariant::from).collect())
    }

    async fn add_variant(&self, product_id: i64, input: &NewVariant) -> Result<ProductVariant> {
        validate_new_variant(input)?;
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        let exists = sqlx::query_scalar::<_, i64>("SELECT id FROM products WHERE id = ?")
            .bind(product_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        if exists.is_none() {
            return Err(StockError::NotFound(format!("producto {product_id}")));
        }

        let size = normalize_optional_text(input.size.as_deref());
        let color = normalize_optional_text(input.color.as_deref());
        let label = derive_variant_label(size.as_deref(), color.as_deref());
        let sku = input.sku.trim();

        let result = sqlx::query(
            "INSERT INTO product_variants \
             (product_id, size, color, sku, barcode, label, is_default) \
             VALUES (?, ?, ?, ?, ?, ?, 0)",
        )
        .bind(product_id)
        .bind(&size)
        .bind(&color)
        .bind(sku)
        .bind(&input.barcode)
        .bind(&label)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let variant_id = result.last_insert_rowid();

        sqlx::query("INSERT INTO stock (variant_id, quantity) VALUES (?, 0)")
            .bind(variant_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        self.fetch_variant(variant_id).await
    }

    async fn update_variant(&self, id: i64, input: &UpdateVariant) -> Result<ProductVariant> {
        validate_update_variant(input)?;
        let size = normalize_optional_text(input.size.as_deref());
        let color = normalize_optional_text(input.color.as_deref());
        let label = derive_variant_label(size.as_deref(), color.as_deref());
        let sku = input.sku.trim();

        let result = sqlx::query(
            "UPDATE product_variants SET size = ?, color = ?, sku = ?, barcode = ?, label = ?, \
             updated_at = datetime('now') WHERE id = ?",
        )
        .bind(&size)
        .bind(&color)
        .bind(sku)
        .bind(&input.barcode)
        .bind(&label)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(StockError::NotFound(format!("variante {id}")));
        }
        self.fetch_variant(id).await
    }

    async fn delete_variant(&self, id: i64) -> Result<()> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;
        let product_id =
            sqlx::query_scalar::<_, i64>("SELECT product_id FROM product_variants WHERE id = ?")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?
                .ok_or_else(|| StockError::NotFound(format!("variante {id}")))?;

        let variant_count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM product_variants WHERE product_id = ?",
        )
        .bind(product_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if variant_count <= 1 {
            return Err(StockError::Validation(
                "Un producto debe tener al menos una variante".into(),
            ));
        }

        sqlx::query("DELETE FROM product_variants WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }
}

#[async_trait]
impl InventoryRepository for SqliteStorage {
    async fn register_movement(&self, input: &NewMovement) -> Result<StockMovement> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;

        let exists = sqlx::query_scalar::<_, i64>("SELECT id FROM product_variants WHERE id = ?")
            .bind(input.variant_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        if exists.is_none() {
            return Err(StockError::NotFound(format!(
                "variante {}",
                input.variant_id
            )));
        }

        let current_stock =
            sqlx::query_scalar::<_, i64>("SELECT quantity FROM stock WHERE variant_id = ?")
                .bind(input.variant_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?
                .unwrap_or(0);

        let new_stock = apply_movement(
            input.variant_id,
            current_stock,
            input.movement_type,
            input.quantity,
        )?;

        sqlx::query(
            "INSERT INTO stock (variant_id, quantity) VALUES (?, ?) \
             ON CONFLICT(variant_id) DO UPDATE SET quantity = excluded.quantity",
        )
        .bind(input.variant_id)
        .bind(new_stock)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let result = sqlx::query(
            "INSERT INTO stock_movements \
             (variant_id, movement_type, quantity, reference, note) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(input.variant_id)
        .bind(input.movement_type.as_str())
        .bind(input.quantity)
        .bind(&input.reference)
        .bind(&input.note)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let movement_id = result.last_insert_rowid();

        let query = format!("{MOVEMENT_SELECT} WHERE m.id = ?");
        let row = sqlx::query_as::<_, MovementRow>(&query)
            .bind(movement_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        StockMovement::try_from(row)
    }

    async fn list_movements(
        &self,
        product_id: Option<i64>,
        variant_id: Option<i64>,
        limit: Option<i64>,
    ) -> Result<Vec<StockMovement>> {
        let limit = limit.unwrap_or(DEFAULT_MOVEMENTS_LIMIT);
        if limit <= 0 {
            return Err(StockError::Validation(
                "El límite debe ser mayor que cero".into(),
            ));
        }
        let query = format!(
            "{MOVEMENT_SELECT} \
             WHERE (? IS NULL OR v.product_id = ?) AND (? IS NULL OR m.variant_id = ?) \
             ORDER BY m.created_at DESC, m.id DESC LIMIT ?"
        );
        let rows = sqlx::query_as::<_, MovementRow>(&query)
            .bind(product_id)
            .bind(product_id)
            .bind(variant_id)
            .bind(variant_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        rows.into_iter()
            .map(StockMovement::try_from)
            .collect::<Result<Vec<_>>>()
    }

    async fn list_variants_with_stock(
        &self,
        product_id: Option<i64>,
    ) -> Result<Vec<VariantWithStock>> {
        let query = format!(
            "{VARIANT_WITH_STOCK_SELECT} \
             WHERE (? IS NULL OR v.product_id = ?) \
             ORDER BY v.product_id ASC, v.id ASC"
        );
        let rows = sqlx::query_as::<_, VariantWithStockRow>(&query)
            .bind(product_id)
            .bind(product_id)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(VariantWithStock::from).collect())
    }

    async fn get_stock(&self, variant_id: i64) -> Result<i64> {
        let quantity = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT s.quantity FROM product_variants v \
             LEFT JOIN stock s ON s.variant_id = v.id WHERE v.id = ?",
        )
        .bind(variant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| StockError::NotFound(format!("variante {variant_id}")))?;
        Ok(quantity.unwrap_or(0))
    }

    async fn low_stock_items(&self) -> Result<Vec<LowStockItem>> {
        #[derive(Debug, FromRow)]
        struct LowStockRow {
            variant_id: i64,
            product_id: i64,
            product_name: String,
            sku: String,
            size: Option<String>,
            color: Option<String>,
            label: String,
            quantity: i64,
        }

        let rows = sqlx::query_as::<_, LowStockRow>(
            "SELECT v.id AS variant_id, v.product_id, p.name AS product_name, v.sku, \
             v.size, v.color, v.label, COALESCE(s.quantity, 0) AS quantity \
             FROM product_variants v \
             JOIN products p ON p.id = v.product_id \
             LEFT JOIN stock s ON s.variant_id = v.id \
             WHERE COALESCE(s.quantity, 0) < ? \
             ORDER BY COALESCE(s.quantity, 0) ASC, v.product_id ASC, v.id ASC",
        )
        .bind(LOW_STOCK_THRESHOLD)
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(|row| LowStockItem {
                variant_id: row.variant_id,
                product_id: row.product_id,
                product_name: row.product_name,
                sku: row.sku,
                size: row.size,
                color: row.color,
                label: row.label,
                quantity: row.quantity,
            })
            .collect())
    }
}

#[async_trait]
impl DashboardRepository for SqliteStorage {
    async fn dashboard_summary(&self) -> Result<DashboardSummary> {
        let total_productos = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM products")
            .fetch_one(&self.pool)
            .await
            .map_err(map_db_error)?;

        let valor_inventario_cents = sqlx::query_scalar::<_, i64>(
            "SELECT COALESCE(SUM(COALESCE(s.quantity, 0) * p.sale_price_cents), 0) \
             FROM products p \
             JOIN product_variants v ON v.product_id = p.id \
             LEFT JOIN stock s ON s.variant_id = v.id",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        let productos_stock_bajo = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM product_variants v \
             LEFT JOIN stock s ON s.variant_id = v.id \
             WHERE COALESCE(s.quantity, 0) < ?",
        )
        .bind(LOW_STOCK_THRESHOLD)
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        let ultimos_movimientos = self
            .list_movements(None, None, Some(RECENT_MOVEMENTS_LIMIT))
            .await?;

        Ok(DashboardSummary {
            total_productos,
            valor_inventario_cents,
            productos_stock_bajo,
            ultimos_movimientos,
        })
    }
}
