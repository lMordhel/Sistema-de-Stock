import { beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import {
  addVariant,
  deleteVariant,
  listMovements,
  listVariants,
  listVariantsWithStock,
  lowStockItems,
  updateVariant,
} from "./api";

describe("variant commands", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue([]);
  });

  it("requests variants with stock for all products", async () => {
    const result = await listVariantsWithStock();

    expect(invokeMock).toHaveBeenCalledWith("list_variants_with_stock", {
      productId: null,
    });
    expect(result).toEqual([]);
  });

  it("requests variants with stock filtered by product", async () => {
    await listVariantsWithStock(3);

    expect(invokeMock).toHaveBeenCalledWith("list_variants_with_stock", {
      productId: 3,
    });
  });

  it("requests the variants of a product", async () => {
    const result = await listVariants(3);

    expect(invokeMock).toHaveBeenCalledWith("list_variants", { productId: 3 });
    expect(result).toEqual([]);
  });

  it("adds a variant to a product", async () => {
    const input = { size: "S", color: "Negro", sku: "CAM-S", barcode: null };
    invokeMock.mockResolvedValue({ id: 1, ...input });

    await addVariant(3, input);

    expect(invokeMock).toHaveBeenCalledWith("add_variant", {
      productId: 3,
      input,
    });
  });

  it("updates a variant", async () => {
    const input = { size: "M", color: null, sku: "CAM-M", barcode: null };

    await updateVariant(7, input);

    expect(invokeMock).toHaveBeenCalledWith("update_variant", {
      id: 7,
      input,
    });
  });

  it("deletes a variant", async () => {
    await deleteVariant(7);

    expect(invokeMock).toHaveBeenCalledWith("delete_variant", { id: 7 });
  });

  it("requests low stock items", async () => {
    const result = await lowStockItems();

    expect(invokeMock).toHaveBeenCalledWith("low_stock_items");
    expect(result).toEqual([]);
  });
});

describe("listMovements", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue([]);
  });

  it("forwards product, variant and limit filters", async () => {
    await listMovements(1, 2, 50);

    expect(invokeMock).toHaveBeenCalledWith("list_movements", {
      productId: 1,
      variantId: 2,
      limit: 50,
    });
  });

  it("sends null for omitted filters", async () => {
    await listMovements();

    expect(invokeMock).toHaveBeenCalledWith("list_movements", {
      productId: null,
      variantId: null,
      limit: null,
    });
  });
});
