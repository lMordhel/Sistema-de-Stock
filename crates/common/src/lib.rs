//! Shared types and error handling for the Sistema de Stock workspace.

// Re-export `serde` so the rest of the workspace serializes types
// consistently through `stock_common`.
pub use serde;

/// Error type shared across the application crates.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, serde::Serialize, serde::Deserialize)]
pub enum StockError {
    /// The requested resource does not exist.
    #[error("No encontrado: {0}")]
    NotFound(String),
    /// Input failed a business validation rule.
    #[error("Validación: {0}")]
    Validation(String),
    /// Input conflicts with an existing resource (for example a duplicate SKU).
    #[error("Conflicto: {0}")]
    Conflict(String),
    /// A stock movement would leave the product with negative stock.
    #[error("Stock insuficiente para producto {product_id}: disponible {available}, solicitado {requested}")]
    InsufficientStock {
        product_id: i64,
        available: i64,
        requested: i64,
    },
    /// Persistence layer failure.
    #[error("Error de base de datos: {0}")]
    Database(String),
    /// Any other error carrying a human-readable message.
    #[error("{0}")]
    Other(String),
}

/// Convenience [`Result`](std::result::Result) alias using [`StockError`].
pub type Result<T> = std::result::Result<T, StockError>;
