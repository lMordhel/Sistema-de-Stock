//! Shared types and error handling for the Sistema de Stock workspace.

// Re-export `serde` so the rest of the workspace serializes types
// consistently through `stock_common`.
pub use serde;

/// Error type shared across the application crates.
///
/// This is a scaffold; concrete variants will be introduced together with the
/// business rules in later phases.
#[derive(Debug, thiserror::Error)]
pub enum StockError {
    /// A generic error carrying a human-readable message.
    #[error("{0}")]
    Other(String),
}

/// Convenience [`Result`](std::result::Result) alias using [`StockError`].
pub type Result<T> = std::result::Result<T, StockError>;
