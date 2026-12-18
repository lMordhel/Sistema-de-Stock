# Production Rust, Tokio Async & Zero-Copy Memory Safety — Extended Rules (`rust-best-practices`)

Build high-performance Rust binaries and services with axum, thiserror, bounded channels, and minimal allocations. Official verified blueprint for Cursor, Claude Code, OpenCode, Codex, and Windsurf.

```rust
use std::time::Duration;
use tokio::time::timeout;

pub async fn run_bounded<F, T>(fut: F) -> Result<T, &'static str>
where F: std::future::Future<Output = Result<T, &'static str>> {
    timeout(Duration::from_secs(8), fut).await.map_err(|_| "timeout")?
}
```
