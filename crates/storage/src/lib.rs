//! Persistence layer for the Sistema de Stock application.
//!
//! Built on SQLx with SQLite in v1 (migrable a PostgreSQL en la fase de API).
//! SQL migrations live in the `migrations/` directory.

pub use sqlx;

/// SQL migrations for the database schema.
///
/// Migration files live under `migrations/` and will be applied with
/// [SQLx Migrate](https://docs.rs/sqlx/latest/sqlx/migrate/index.html) once
/// the domain layer lands in T2.
pub mod migrations {
    /// Location of the SQL migration files within this crate.
    pub const DIR: &str = "migrations";
}
