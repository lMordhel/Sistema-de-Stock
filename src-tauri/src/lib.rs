// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

// Wire the workspace layers into the desktop binary. The domain (`stock-core`),
// persistence (`stock-storage`) and shared types (`stock-common`) crates back
// the Tauri commands below, making the layered architecture (S2) explicit.
pub use stock_common;
pub use stock_core;
pub use stock_storage;

use stock_core::{
    Category, CategoryRepository, DashboardRepository, DashboardSummary, InventoryRepository,
    LowStockItem, NewCategory, NewMovement, NewProduct, NewVariant, Product, ProductRepository,
    ProductVariant, StockMovement, UpdateCategory, UpdateProduct, UpdateVariant, VariantWithStock,
};
use stock_storage::SqliteStorage;
use tauri::{Manager, State};

/// Shared application state holding the SQLite storage.
pub struct AppState {
    pub storage: SqliteStorage,
}

type CommandResult<T> = Result<T, String>;

#[tauri::command]
async fn list_categories(state: State<'_, AppState>) -> CommandResult<Vec<Category>> {
    state
        .storage
        .list_categories()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_category(
    state: State<'_, AppState>,
    input: NewCategory,
) -> CommandResult<Category> {
    state
        .storage
        .create_category(&input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_category(
    state: State<'_, AppState>,
    id: i64,
    input: UpdateCategory,
) -> CommandResult<Category> {
    state
        .storage
        .update_category(id, &input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_category(state: State<'_, AppState>, id: i64) -> CommandResult<()> {
    state
        .storage
        .delete_category(id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_products(state: State<'_, AppState>) -> CommandResult<Vec<Product>> {
    state
        .storage
        .list_products()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_product(state: State<'_, AppState>, id: i64) -> CommandResult<Product> {
    state
        .storage
        .get_product(id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_product(state: State<'_, AppState>, input: NewProduct) -> CommandResult<Product> {
    state
        .storage
        .create_product(&input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_product(
    state: State<'_, AppState>,
    id: i64,
    input: UpdateProduct,
) -> CommandResult<Product> {
    state
        .storage
        .update_product(id, &input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_product(state: State<'_, AppState>, id: i64) -> CommandResult<()> {
    state
        .storage
        .delete_product(id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_variants(
    state: State<'_, AppState>,
    product_id: i64,
) -> CommandResult<Vec<ProductVariant>> {
    state
        .storage
        .list_variants(product_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_variant(
    state: State<'_, AppState>,
    product_id: i64,
    input: NewVariant,
) -> CommandResult<ProductVariant> {
    state
        .storage
        .add_variant(product_id, &input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_variant(
    state: State<'_, AppState>,
    id: i64,
    input: UpdateVariant,
) -> CommandResult<ProductVariant> {
    state
        .storage
        .update_variant(id, &input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_variant(state: State<'_, AppState>, id: i64) -> CommandResult<()> {
    state
        .storage
        .delete_variant(id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_variants_with_stock(
    state: State<'_, AppState>,
    product_id: Option<i64>,
) -> CommandResult<Vec<VariantWithStock>> {
    state
        .storage
        .list_variants_with_stock(product_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn register_movement(
    state: State<'_, AppState>,
    input: NewMovement,
) -> CommandResult<StockMovement> {
    state
        .storage
        .register_movement(&input)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_movements(
    state: State<'_, AppState>,
    product_id: Option<i64>,
    variant_id: Option<i64>,
    limit: Option<i64>,
) -> CommandResult<Vec<StockMovement>> {
    state
        .storage
        .list_movements(product_id, variant_id, limit)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn dashboard_summary(state: State<'_, AppState>) -> CommandResult<DashboardSummary> {
    state
        .storage
        .dashboard_summary()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn low_stock_items(state: State<'_, AppState>) -> CommandResult<Vec<LowStockItem>> {
    state
        .storage
        .low_stock_items()
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("stock.db");
            let storage = tauri::async_runtime::block_on(SqliteStorage::open(&db_path))?;
            app.manage(AppState { storage });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_categories,
            create_category,
            update_category,
            delete_category,
            list_products,
            get_product,
            create_product,
            update_product,
            delete_product,
            list_variants,
            add_variant,
            update_variant,
            delete_variant,
            list_variants_with_stock,
            register_movement,
            list_movements,
            dashboard_summary,
            low_stock_items
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
