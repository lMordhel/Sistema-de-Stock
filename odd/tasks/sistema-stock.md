# Sistema de Stock (Rust + Tauri 2)

Sistema de escritorio de control de stock. Monolito modular: Tauri 2 + React/TS + SQLx (SQLite en v1, PostgreSQL en fase futura con API Axum). Base: `stack.md`.

## Specs

- **S1 — Stack tecnológico** (de `stack.md` §1): Rust (principal), Tauri 2, React + TypeScript, PostgreSQL, Tailwind CSS, SQLx + PostgreSQL. Complementarias: Tokio, Axum, Serde, UUID, Chrono, Tracing, SQLx Migrate, Vitest, Cargo Test. *(v1 usa SQLite; Postgres queda para la fase de API.)*
- **S2 — Arquitectura monolito modular** (de `stack.md` §2): "no conectaremos React directamente a PostgreSQL. El acceso a los datos estará controlado por Rust." Sin microservicios. Capas: Frontend (React) → Tauri Commands/IPC → Rust (casos de uso, validaciones, reglas) → SQLx → DB.
- **S3 — Módulos funcionales** (de `stack.md` §3): Dashboard, Productos, Control de inventario, Proveedores, Reportes, Administración.
- **S4 — Movimientos de inventario** (de `stack.md` §4): tipos entrada / salida / ajuste / devolución; cada movimiento registra producto, cantidad, tipo, fecha, usuario y referencia; "las operaciones deben ejecutarse dentro de transacciones SQL para evitar inconsistencias."
- **S5 — Decisiones de planificación** (del usuario): base de datos SQLite embebida en v1 con capa de persistencia desacoplada (migrable a Postgres); MVP = Productos + Inventario + Dashboard; single-user sin login (usuarios/roles en fase posterior).
- **S6 — Variantes y tallas** (requisito añadido): el requisito de tallas no estaba en el spec original (hueco de especificación). El modelo de una sola cantidad por producto no sirve para ropa: hay que separar modelo de variante. Cada producto tiene al menos una variante (si no tiene tallas, una variante "Único"), y el stock, los movimientos, el SKU y el código de barras viven en la variante. Decisión del usuario: atributos con **columnas fijas `size` y `color`** en `product_variants`; refactor **antes** de la Fase 2.

## Tasks

- **T1 — Fase 0: Scaffolding** (S1, S2) · ruta: escritor `gentle-ai-worker` · commit `562c661` `chore: scaffold Tauri 2 + React/TS + SQLx workspace` ✅
- **T2a — Fase 1: Backend núcleo** (S3, S4, S5) · ruta: escritor `gentle-ai-worker` · commit `241b147` `feat: catalog, inventory movements and dashboard backend` ✅
- **T2b — Fase 1: Frontend** (S3, S5) · ruta: escritor · commit `c11053f` `feat: product, category, inventory and dashboard views` ✅
- **T2c — Fase 1: Comandos de stock** (S3, S4) · ruta: escritor · commit `1816d27` `feat: expose stock quantity and low stock items` ✅
- **T2d — Fase 1: Frontend consume stock real** (S3) · ruta: escritor · commit `25ee1ae` `refactor: read stock from backend instead of movement history` ✅
- **T2e — Fase 1: Config de builds rápidos** (S1) · ruta: escritor · commit `d64bba7` `chore: speed up dev builds` ✅
- **T2f — Fase 1: Backend de variantes** (S6) · ruta: escritor · commit `feat: variants with stock per size and color`
- **T2g — Fase 1: Frontend de variantes** (S6) · ruta: escritor · commit `feat: manage product variants in the ui`
- ~~**T3 — Fase 2: Proveedores y Compras**~~ · **DESCARTADA** por decisión del usuario: «solo es un sistema de stock, ver la cantidad de productos que ingresan a la tienda». La trazabilidad mínima queda cubierta por el campo `referencia` del movimiento.
- **T4 — Fase 3: Reportes** (S3) · ruta: escritor · commit `feat: reportes de inventario e historial`
- **T5 — Fase 4: Administración** (S3) · ruta: escritor · commit `feat: usuarios, roles, auditoría y backups`
- **T6 — Fase futura: API Axum + PostgreSQL** (S1) · ruta: escritor · commit `feat: api rest axum`
- **T7 — Precios (en pausa, cuando el usuario lo pida)**: reactivar precio de compra/venta en el formulario y la tarjeta de valor de inventario; las columnas siguen en la base con 0 (S3).

## Log

- **L1** — "tengo mente , un sistema de stock en rust , hay aun proto plan en stack.md , planifiquemoslo"
- **L2** — Decisiones: SQLite embebido v1 (capa desacoplada); MVP = Productos + Inventario + Dashboard; single-user sin login.
- **L3** — "arranca con la fase 0 te paso el repositorio (recien lo cree : https://github.com/lMordhel/Sistema-de-Stock)"
- **L4** — Entorno (CachyOS): Rust ausente; instalación vía `sudo pacman -Syu rust` (lo ejecuta el usuario). Tauri system deps ya presentes (webkit2gtk-4.1, gtk3, librsvg, gcc 16).
- **L5** — Fase 0 completa: `cargo build/clippy/test/fmt` + `npm install/build` en verde. Baseline `54a546a` en main; scaffolding `562c661` en feat/stock-system (614 líneas, slice por encima de ~400 por plantilla/iconos generados; límite registrado).
- **L6** — RDD desactivado para el clon (`gentle-ai review mode disable --scope clone`) por decisión del usuario (consumo de tokens). La revisión nativa de la Fase 0 quedó sin resolver (`lens_context_budget_exceeded`: 51 archivos, lock files + iconos superan el presupuesto del revisor) y se resolvió desactivando RDD; se reactivará manualmente cuando el proyecto esté en producción.
- **L7** — "comienza la fase 1". Decisiones de diseño Fase 1: IDs INTEGER AUTOINCREMENT (SKU como clave de negocio única; UUID queda para la fase Postgres), precios en centavos enteros (INTEGER, no REAL: dinero nunca en coma flotante), umbral de stock bajo global = 5, valor de inventario = sale_price_cents.
- **L8** — Fase 1a (backend) completa en `241b147`. Verificación inline (verificador independiente no admitido por formato de la declaración de riesgo): `cargo test --workspace` 7/7 core_flow OK, clippy -D warnings limpio, fmt ok, build ok. Revisado a mano el punto de alto riesgo (Risk: item 1, migración): esquema fiel, `foreign_keys(true)` en ambos constructores, `register_movement` y `create_product` en transacción con rollback por early-return, `stock-core` sin SQLx.
- **L9** — Fase 1b (frontend) completa en `c11053f`. Desviación detectada: los comandos Tauri no exponen stock por producto ni ítems de stock bajo (existen `get_stock`/`low_stock_items` en el trait pero no como comandos), así que el frontend derivó el stock leyendo todo el historial (`list_movements(limit=1_000_000)`). Se corrige en T2c (comandos) + T2d (frontend los consume).
- **L10** — Fase 1 CERRADA. `1816d27` expone `list_products_with_stock` (LEFT JOIN, sin N+1) y `low_stock_items`; `25ee1ae` hace que el frontend consuma el stock real (el frontend ya no deriva stock del historial); `d64bba7` acelera los builds (`default-members` sin `src-tauri`, debug solo tablas de línea en nuestros crates y ninguna en dependencias, linker lld, jobs=4). Protocolo de verificación acordado con el usuario: `cargo check -p ...`, `cargo test -p ...`, clippy al cierre, `--workspace` solo una vez por hito.
- **L11** — Corrección de requisito (S6). Texto recibido: «El requisito no estaba escrito. El spec decía "Productos: SKU, código de barras, categorías, unidades, precios" y nada de tallas. El agente implementó exactamente lo que decía el spec. Es un hueco de especificación. [...] El modelo actual no sirve para ropa: stock (product_id PK, quantity) -- UNA cantidad por producto. En una tienda de ropa, "Camisa blanca" no tiene una cantidad. Tiene 3 en S, 0 en M, 5 en L. Si guardás un solo número, el sistema miente. La solución de la industria no es "agregar un campo talla". Es separar modelo de variante: Producto "Camisa Oxford" ← lo que diseñás, con precio y categoría; Variante talla S, blanco → 3 ← lo que se cuenta y se escanea; y la decisión clave: todo producto tiene al menos una variante. Si no tiene tallas, tiene una sola variante "Único".» Decisión del usuario: refactorizar ahora (antes de Fase 2) y usar columnas fijas `size` y `color` en `product_variants`.
- **L12** — «el stock es siempre en cantidad de entero, no existe una camisa con el stock 0.3; son 3 o nada» → el backend ya es `i64`/`INTEGER`; se validó también en el formulario (`parseIntegerQuantity`, commit `2f014ba`).
- **L13** — «la idea de este stock es solo para ver cantidad de productos en el almacén, el precio como tal aún no, será para añadir luego» → se quitaron unidad y precios del formulario y del listado, y la tarjeta de valor de inventario del dashboard (commit `522abe6`). Los precios quedan en pausa (T7) y las columnas siguen en la base con 0.
- **L14** — «proveedores y compras no entra, recuerda que solo es un sistema de stock, ver la cantidad de productos que ingresan a la tienda» → **Fase 2 (Proveedores y Compras) descartada**. El alcance queda: núcleo (hecho), reportes, administración, API futura, precios en pausa.
