import { invoke } from "@tauri-apps/api/core";
import type {
  Category,
  DashboardSummary,
  LowStockItem,
  NewCategory,
  NewMovement,
  NewProduct,
  NewVariant,
  Product,
  ProductVariant,
  StockMovement,
  UpdateCategory,
  UpdateProduct,
  UpdateVariant,
  VariantWithStock,
} from "./types";

export function errorMessage(error: unknown): string {
  if (typeof error === "string") {
    return error;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}

export function listCategories(): Promise<Category[]> {
  return invoke<Category[]>("list_categories");
}

export function createCategory(input: NewCategory): Promise<Category> {
  return invoke<Category>("create_category", { input });
}

export function updateCategory(
  id: number,
  input: UpdateCategory,
): Promise<Category> {
  return invoke<Category>("update_category", { id, input });
}

export function deleteCategory(id: number): Promise<void> {
  return invoke<void>("delete_category", { id });
}

export function listProducts(): Promise<Product[]> {
  return invoke<Product[]>("list_products");
}

export function getProduct(id: number): Promise<Product> {
  return invoke<Product>("get_product", { id });
}

export function createProduct(input: NewProduct): Promise<Product> {
  return invoke<Product>("create_product", { input });
}

export function updateProduct(
  id: number,
  input: UpdateProduct,
): Promise<Product> {
  return invoke<Product>("update_product", { id, input });
}

export function deleteProduct(id: number): Promise<void> {
  return invoke<void>("delete_product", { id });
}

export function listVariants(productId: number): Promise<ProductVariant[]> {
  return invoke<ProductVariant[]>("list_variants", { productId });
}

export function addVariant(
  productId: number,
  input: NewVariant,
): Promise<ProductVariant> {
  return invoke<ProductVariant>("add_variant", { productId, input });
}

export function updateVariant(
  id: number,
  input: UpdateVariant,
): Promise<ProductVariant> {
  return invoke<ProductVariant>("update_variant", { id, input });
}

export function deleteVariant(id: number): Promise<void> {
  return invoke<void>("delete_variant", { id });
}

export function listVariantsWithStock(
  productId?: number,
): Promise<VariantWithStock[]> {
  return invoke<VariantWithStock[]>("list_variants_with_stock", {
    productId: productId ?? null,
  });
}

export function registerMovement(input: NewMovement): Promise<StockMovement> {
  return invoke<StockMovement>("register_movement", { input });
}

export function listMovements(
  productId?: number,
  variantId?: number,
  limit?: number,
): Promise<StockMovement[]> {
  return invoke<StockMovement[]>("list_movements", {
    productId: productId ?? null,
    variantId: variantId ?? null,
    limit: limit ?? null,
  });
}

export function dashboardSummary(): Promise<DashboardSummary> {
  return invoke<DashboardSummary>("dashboard_summary");
}

export function lowStockItems(): Promise<LowStockItem[]> {
  return invoke<LowStockItem[]>("low_stock_items");
}
