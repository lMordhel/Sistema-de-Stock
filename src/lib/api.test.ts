import { beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

import { listProductsWithStock, lowStockItems } from "./api";

describe("stock commands", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    invokeMock.mockResolvedValue([]);
  });

  it("requests products together with their current stock", async () => {
    const result = await listProductsWithStock();

    expect(invokeMock).toHaveBeenCalledWith("list_products_with_stock");
    expect(result).toEqual([]);
  });

  it("requests low stock items", async () => {
    const result = await lowStockItems();

    expect(invokeMock).toHaveBeenCalledWith("low_stock_items");
    expect(result).toEqual([]);
  });
});
