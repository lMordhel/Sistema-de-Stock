export type MovementType = "entrada" | "salida" | "ajuste" | "devolucion";

export interface Category {
  id: number;
  name: string;
  description: string | null;
}

export interface Product {
  id: number;
  name: string;
  category_id: number | null;
  unit: string;
  purchase_price_cents: number;
  sale_price_cents: number;
  image_path: string | null;
  created_at: string;
  updated_at: string;
}

export interface ProductVariant {
  id: number;
  product_id: number;
  size: string | null;
  color: string | null;
  sku: string;
  barcode: string | null;
  label: string;
  is_default: boolean;
  created_at: string;
  updated_at: string;
}

export interface VariantWithStock extends ProductVariant {
  stock_quantity: number;
}

export interface LowStockItem {
  variant_id: number;
  product_id: number;
  product_name: string;
  sku: string;
  size: string | null;
  color: string | null;
  label: string;
  quantity: number;
}

export interface StockMovement {
  id: number;
  variant_id: number;
  product_id: number;
  product_name: string;
  sku: string;
  variant_label: string;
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

export interface NewVariant {
  size: string | null;
  color: string | null;
  sku: string;
  barcode: string | null;
}

export type UpdateVariant = NewVariant;

export interface NewProduct {
  name: string;
  category_id: number | null;
  unit: string;
  purchase_price_cents: number;
  sale_price_cents: number;
  image_path: string | null;
  variants: NewVariant[];
}

export interface UpdateProduct {
  name: string;
  category_id: number | null;
  unit: string;
  purchase_price_cents: number;
  sale_price_cents: number;
  image_path: string | null;
}

export interface NewMovement {
  variant_id: number;
  movement_type: MovementType;
  quantity: number;
  reference: string | null;
  note: string | null;
}
