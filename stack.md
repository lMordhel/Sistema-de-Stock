# 1. Stack tecnológico propuesto

- **Rust** *(Principal)* — Lenguaje principal · Backend y lógica de negocio
- **Tauri 2** — Framework de escritorio multiplataforma
- **React + TypeScript** — Frontend · Interfaz y componentes
- **PostgreSQL** — Base de datos relacional
- **Tailwind CSS** — Sistema de estilos
- **SQLx + PostgreSQL** — Persistencia y consultas asíncronas

## Herramientas complementarias

| Tecnología | Responsabilidad |
| :--- | :--- |
| `Tokio` | Runtime asíncrono |
| `Axum` | API HTTP para futura expansión |
| `Serde` | Serialización de datos |
| `UUID` | Identificadores |
| `Chrono` | Fechas y horarios |
| `Tracing` | Logging y diagnóstico |
| `SQLx Migrate` | Migraciones SQL |
| `Vitest` | Pruebas frontend |
| `Cargo Test` | Pruebas Rust |

> **¿Por qué Tauri 2?**
>
> Porque permite desarrollar aplicaciones de escritorio con tecnologías web y lógica nativa en Rust. Además, tiene soporte para Linux y Windows.

---

# 2. Arquitectura propuesta

Mi recomendación es una arquitectura modular, separando responsabilidades.

```text
Stock Management System
├── Frontend (React + TypeScript)
│   └── Dashboard · Productos · Inventario · Reportes
│         │
│         ▼  Tauri Commands / IPC
├── Desktop Application (Rust + Tauri 2)
│   └── Casos de uso · Validaciones · Reglas de negocio
│         │
│         ▼  SQLx
├── Database (PostgreSQL)
│   └── Productos · Movimientos · Usuarios · Categorías
│
└── Futura expansión: Axum REST API (Fase futura)
```

Permite incorporar clientes remotos, sincronización y múltiples dispositivos sin acoplar la lógica de negocio a la interfaz.

> **Una decisión importante:** no conectaremos React directamente a PostgreSQL. El acceso a los datos estará controlado por Rust.
>
> Tampoco introduciría microservicios. Para este proyecto, un monolito modular es mucho más razonable.

---

# 3. Módulos funcionales

Propongo los siguientes módulos para el sistema.

## 01. Dashboard

- Total de productos.
- Valor del inventario.
- Productos con stock bajo.
- Últimos movimientos.
- Indicadores de entradas y salidas.

## 02. Productos

- Registrar y editar productos.
- SKU y código de barras.
- Categorías y unidades.
- Precio de compra y venta.
- Imagen del producto.

## 03. Control de inventario

- Entradas de mercancía.
- Salidas de mercancía.
- Ajustes de inventario.
- Historial de movimientos.
- Control de existencias.

## 04. Proveedores

- Registro de proveedores.
- Datos de contacto.
- Historial de compras.
- Relación con productos.

## 05. Reportes

- Inventario actual.
- Historial de entradas y salidas.
- Productos más movimentados.
- Exportación CSV y PDF.

## 06. Administración

- Usuarios y roles.
- Configuración general.
- Auditoría de operaciones.
- Copias de seguridad.

---

# 4. Diseño de base de datos

PostgreSQL será nuestra base de datos principal.

Propongo empezar con estas entidades:

| Tabla | Responsabilidad |
| :--- | :--- |
| `users` | Usuarios del sistema |
| `roles` | Roles y permisos |
| `products` | Catálogo de productos |
| `categories` | Categorías |
| `suppliers` | Proveedores |
| `stock` | Existencias actuales |
| `stock_movements` | Historial de movimientos |
| `warehouses` | Almacenes |
| `purchases` | Compras |
| `purchase_items` | Detalle de compras |
| `audit_logs` | Registro de operaciones |

## Una decisión importante: movimientos de inventario

No debemos limitarnos a guardar una cantidad de stock.

Debemos tener un registro de movimientos:

- **Entrada:** incrementa existencias.
- **Salida:** disminuye existencias.
- **Ajuste:** corrige diferencias.
- **Devolución:** registra mercancía devuelta.

Cada movimiento debe registrar producto, cantidad, tipo, fecha, usuario y referencia.

> Además, las operaciones deben ejecutarse dentro de transacciones SQL para evitar inconsistencias.
