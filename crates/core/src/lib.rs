//! Domain layer for the Sistema de Stock application.
//!
//! Owns the business entities and use cases. Intentionally empty in this
//! scaffolding phase; productos, inventario and dashboard arrive in T2.

pub use stock_common::{Result, StockError};

/// Domain entities (productos, movimientos de inventario, etc.).
pub mod entities {}

/// Application use cases (registrar producto, registrar movimiento, etc.).
pub mod use_cases {}
