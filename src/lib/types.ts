export type MovementType = "entrada" | "salida" | "ajuste" | "devolucion";

export interface Category {
  id: number;
  name: string;
  description: string | null;
}

export interface Product {
  id: number;
  sku: string;
  barcode: string | null;
  name: string;
  category_id: number | null;
  unit: string;
  purchase_price_cents: number;
  sale_price_cents: number;
  image_path: string | null;
  created_at: string;
  updated_at: string;
}

export interface ProductWithStock extends Product {
  stock_quantity: number;
}

export interface LowStockItem {
  product_id: number;
  sku: string;
  name: string;
  quantity: number;
}

export interface StockMovement {
  id: number;
  product_id: number;
  movement_type: MovementType;
  quantity: number;
  reference: string | null;
  note: string | null;
  created_at: string;
}

export interface DashboardSummary {
  total_productos: number;
  valor_inventario_cents: number;
  productos_stock_bajo: number;
  ultimos_movimientos: StockMovement[];
}

export interface NewCategory {
  name: string;
  description: string | null;
}

export type UpdateCategory = NewCategory;

export interface NewProduct {
  sku: string;
  barcode: string | null;
  name: string;
  category_id: number | null;
  unit: string;
  purchase_price_cents: number;
  sale_price_cents: number;
  image_path: string | null;
}

export type UpdateProduct = NewProduct;

export interface NewMovement {
  product_id: number;
  movement_type: MovementType;
  quantity: number;
  reference: string | null;
  note: string | null;
}
