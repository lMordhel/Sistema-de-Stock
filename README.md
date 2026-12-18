# Sistema de Stock

Aplicación de escritorio de control de stock, construida como **monolito modular**.

## Stack

- **Rust** — lógica de negocio
- **Tauri 2** — aplicación de escritorio multiplataforma
- **React + TypeScript + Vite** — frontend
- **Tailwind CSS** — estilos
- **SQLx + SQLite** — persistencia (v1; PostgreSQL queda para la fase de API)

## Estructura

```
src-tauri/        Aplicación Tauri 2 (crate `stock-desktop`)
crates/common/    Tipos y errores compartidos (`stock-common`)
crates/core/      Dominio y casos de uso (`stock-core`)
crates/storage/   Persistencia SQLx + migraciones (`stock-storage`)
src/              Frontend React
```

## Requisitos

- Rust (stable) con `cargo`
- Node.js y npm
- Dependencias de sistema de Tauri en Linux (webkit2gtk-4.1, gtk3, librsvg, ...)

## Cómo correr (desarrollo)

```sh
npm install
npm run tauri dev
```

## Build

```sh
npm run build                # frontend
cargo build --workspace      # crates Rust
```

## Verificación

```sh
cargo fmt --check --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run build
```
