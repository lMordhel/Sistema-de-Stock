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
    apply_movement, validate_new_category, validate_new_product, validate_update_category,
    validate_update_product, Category, CategoryRepository, DashboardRepository, DashboardSummary,
    InventoryRepository, LowStockItem, MovementType, NewCategory, NewMovement, NewProduct, Product,
    ProductRepository, ProductWithStock, StockMovement, UpdateCategory, UpdateProduct,
    DEFAULT_MOVEMENTS_LIMIT, LOW_STOCK_THRESHOLD, RECENT_MOVEMENTS_LIMIT,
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
    sku: String,
    barcode: Option<String>,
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
            sku: row.sku,
            barcode: row.barcode,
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
struct ProductWithStockRow {
    #[sqlx(flatten)]
    product: ProductRow,
    stock_quantity: i64,
}

impl From<ProductWithStockRow> for ProductWithStock {
    fn from(row: ProductWithStockRow) -> Self {
        ProductWithStock {
            product: Product::from(row.product),
            stock_quantity: row.stock_quantity,
        }
    }
}

#[derive(Debug, FromRow)]
struct MovementRow {
    id: i64,
    product_id: i64,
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
            product_id: row.product_id,
            movement_type,
            quantity: row.quantity,
            reference: row.reference,
            note: row.note,
            created_at: row.created_at,
        })
    }
}

const PRODUCT_SELECT: &str = "SELECT id, sku, barcode, name, category_id, unit, \
     purchase_price_cents, sale_price_cents, image_path, created_at, updated_at FROM products";

const PRODUCT_WITH_STOCK_SELECT: &str = "SELECT p.*, COALESCE(s.quantity, 0) AS stock_quantity \
     FROM products p LEFT JOIN stock s ON s.product_id = p.id";

const MOVEMENT_SELECT: &str = "SELECT id, product_id, movement_type, quantity, reference, note, \
     created_at FROM stock_movements";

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

    async fn list_products_with_stock(&self) -> Result<Vec<ProductWithStock>> {
        let query = format!("{PRODUCT_WITH_STOCK_SELECT} ORDER BY p.id ASC");
        let rows = sqlx::query_as::<_, ProductWithStockRow>(&query)
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(ProductWithStock::from).collect())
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
             (sku, barcode, name, category_id, unit, purchase_price_cents, sale_price_cents, image_path) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&input.sku)
        .bind(&input.barcode)
        .bind(&input.name)
        .bind(input.category_id)
        .bind(&input.unit)
        .bind(input.purchase_price_cents)
        .bind(input.sale_price_cents)
        .bind(&input.image_path)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let id = result.last_insert_rowid();
        sqlx::query("INSERT INTO stock (product_id, quantity) VALUES (?, 0)")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        tx.commit().await.map_err(map_db_error)?;
        self.get_product(id).await
    }

    async fn update_product(&self, id: i64, input: &UpdateProduct) -> Result<Product> {
        validate_update_product(input)?;
        let result = sqlx::query(
            "UPDATE products SET sku = ?, barcode = ?, name = ?, category_id = ?, unit = ?, \
             purchase_price_cents = ?, sale_price_cents = ?, image_path = ?, \
             updated_at = datetime('now') WHERE id = ?",
        )
        .bind(&input.sku)
        .bind(&input.barcode)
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
}

#[async_trait]
impl InventoryRepository for SqliteStorage {
    async fn register_movement(&self, input: &NewMovement) -> Result<StockMovement> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;

        let exists = sqlx::query_scalar::<_, i64>("SELECT id FROM products WHERE id = ?")
            .bind(input.product_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        if exists.is_none() {
            return Err(StockError::NotFound(format!(
                "producto {}",
                input.product_id
            )));
        }

        let current_stock =
            sqlx::query_scalar::<_, i64>("SELECT quantity FROM stock WHERE product_id = ?")
                .bind(input.product_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?
                .unwrap_or(0);

        let new_stock = apply_movement(
            input.product_id,
            current_stock,
            input.movement_type,
            input.quantity,
        )?;

        sqlx::query(
            "INSERT INTO stock (product_id, quantity) VALUES (?, ?) \
             ON CONFLICT(product_id) DO UPDATE SET quantity = excluded.quantity",
        )
        .bind(input.product_id)
        .bind(new_stock)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let result = sqlx::query(
            "INSERT INTO stock_movements \
             (product_id, movement_type, quantity, reference, note) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(input.product_id)
        .bind(input.movement_type.as_str())
        .bind(input.quantity)
        .bind(&input.reference)
        .bind(&input.note)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let movement_id = result.last_insert_rowid();

        let query = format!("{MOVEMENT_SELECT} WHERE id = ?");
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
        limit: Option<i64>,
    ) -> Result<Vec<StockMovement>> {
        let limit = limit.unwrap_or(DEFAULT_MOVEMENTS_LIMIT);
        if limit <= 0 {
            return Err(StockError::Validation(
                "El límite debe ser mayor que cero".into(),
            ));
        }
        let rows = match product_id {
            Some(id) => {
                let query = format!(
                    "{MOVEMENT_SELECT} WHERE product_id = ? ORDER BY created_at DESC, id DESC LIMIT ?"
                );
                sqlx::query_as::<_, MovementRow>(&query)
                    .bind(id)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(map_db_error)?
            }
            None => {
                let query = format!("{MOVEMENT_SELECT} ORDER BY created_at DESC, id DESC LIMIT ?");
                sqlx::query_as::<_, MovementRow>(&query)
                    .bind(limit)
                    .fetch_all(&self.pool)
                    .await
                    .map_err(map_db_error)?
            }
        };
        rows.into_iter()
            .map(StockMovement::try_from)
            .collect::<Result<Vec<_>>>()
    }

    async fn get_stock(&self, product_id: i64) -> Result<i64> {
        let quantity = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT s.quantity FROM products p \
             LEFT JOIN stock s ON s.product_id = p.id WHERE p.id = ?",
        )
        .bind(product_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| StockError::NotFound(format!("producto {product_id}")))?;
        Ok(quantity.unwrap_or(0))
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
             FROM products p LEFT JOIN stock s ON s.product_id = p.id",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        let productos_stock_bajo = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM products p \
             LEFT JOIN stock s ON s.product_id = p.id \
             WHERE COALESCE(s.quantity, 0) < ?",
        )
        .bind(LOW_STOCK_THRESHOLD)
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        let ultimos_movimientos = self
            .list_movements(None, Some(RECENT_MOVEMENTS_LIMIT))
            .await?;

        Ok(DashboardSummary {
            total_productos,
            valor_inventario_cents,
            productos_stock_bajo,
            ultimos_movimientos,
        })
    }

    async fn low_stock_items(&self) -> Result<Vec<LowStockItem>> {
        #[derive(Debug, FromRow)]
        struct LowStockRow {
            product_id: i64,
            sku: String,
            name: String,
            quantity: i64,
        }

        let rows = sqlx::query_as::<_, LowStockRow>(
            "SELECT p.id AS product_id, p.sku, p.name, COALESCE(s.quantity, 0) AS quantity \
             FROM products p LEFT JOIN stock s ON s.product_id = p.id \
             WHERE COALESCE(s.quantity, 0) < ? \
             ORDER BY COALESCE(s.quantity, 0) ASC, p.id ASC",
        )
        .bind(LOW_STOCK_THRESHOLD)
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(|row| LowStockItem {
                product_id: row.product_id,
                sku: row.sku,
                name: row.name,
                quantity: row.quantity,
            })
            .collect())
    }
}
