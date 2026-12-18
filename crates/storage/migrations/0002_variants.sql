-- Variants (S6): move SKU, barcode, stock and movements from products to variants.
--
-- SQLite cannot drop a UNIQUE column in place, so products/stock/stock_movements
-- are rebuilt. `PRAGMA foreign_keys` is ON and sqlx runs this file inside a
-- transaction, where `foreign_keys` cannot be toggled; `defer_foreign_keys` lets
-- the rebuild proceed and `legacy_alter_table` keeps child FK clauses pointing
-- at the real table names while the old tables are staged out of the way.

PRAGMA defer_foreign_keys = ON;
PRAGMA legacy_alter_table = ON;

-- 1. Rebuild products without sku/barcode, preserving ids and timestamps.
ALTER TABLE products RENAME TO products_old;

CREATE TABLE products (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  unit TEXT NOT NULL DEFAULT 'unit',
  purchase_price_cents INTEGER NOT NULL DEFAULT 0,
  sale_price_cents INTEGER NOT NULL DEFAULT 0,
  image_path TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO products (
  id, name, category_id, unit, purchase_price_cents, sale_price_cents,
  image_path, created_at, updated_at
)
SELECT
  id, name, category_id, unit, purchase_price_cents, sale_price_cents,
  image_path, created_at, updated_at
FROM products_old;

-- 2. Create variants: every existing product gets its default "Único" variant.
CREATE TABLE product_variants (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  product_id INTEGER NOT NULL REFERENCES products(id) ON DELETE CASCADE,
  size TEXT,
  color TEXT,
  sku TEXT NOT NULL UNIQUE,
  barcode TEXT,
  label TEXT NOT NULL,
  is_default INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_product_variants_product ON product_variants(product_id);

INSERT INTO product_variants (
  product_id, size, color, sku, barcode, label, is_default,
  created_at, updated_at
)
SELECT
  id, NULL, NULL, sku, barcode, 'Único', 1, created_at, updated_at
FROM products_old
ORDER BY id;

-- 3. Rebuild stock against variants, moving each product row to its default variant.
CREATE TABLE stock_new (
  variant_id INTEGER PRIMARY KEY REFERENCES product_variants(id) ON DELETE CASCADE,
  quantity INTEGER NOT NULL DEFAULT 0
);

INSERT INTO stock_new (variant_id, quantity)
SELECT v.id, COALESCE(s.quantity, 0)
FROM product_variants v
LEFT JOIN stock s ON s.product_id = v.product_id
WHERE v.is_default = 1
ORDER BY v.id;

-- 4. Rebuild stock_movements against variants, preserving ids and timestamps.
CREATE TABLE stock_movements_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  variant_id INTEGER NOT NULL REFERENCES product_variants(id) ON DELETE CASCADE,
  movement_type TEXT NOT NULL CHECK (movement_type IN ('entrada','salida','ajuste','devolucion')),
  quantity INTEGER NOT NULL,
  reference TEXT,
  note TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO stock_movements_new (
  id, variant_id, movement_type, quantity, reference, note, created_at
)
SELECT
  m.id, v.id, m.movement_type, m.quantity, m.reference, m.note, m.created_at
FROM stock_movements m
JOIN product_variants v ON v.product_id = m.product_id AND v.is_default = 1
ORDER BY m.id;

-- 5. Swap tables in place.
DROP TABLE stock;
DROP TABLE stock_movements;
DROP TABLE products_old;

ALTER TABLE stock_new RENAME TO stock;
ALTER TABLE stock_movements_new RENAME TO stock_movements;
CREATE INDEX idx_stock_movements_variant ON stock_movements(variant_id, created_at);

PRAGMA legacy_alter_table = OFF;
