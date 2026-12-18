import { describe, expect, it } from "vitest";
import { calculateStockByProduct, movementLabel } from "./movement";

describe("movementLabel", () => {
  it("returns a Spanish label for every movement type", () => {
    expect(movementLabel("entrada")).toBe("Entrada");
    expect(movementLabel("salida")).toBe("Salida");
    expect(movementLabel("ajuste")).toBe("Ajuste");
    expect(movementLabel("devolucion")).toBe("Devolución");
  });
});

describe("calculateStockByProduct", () => {
  it("sums signed movements per product", () => {
    const stock = calculateStockByProduct([
      { product_id: 1, movement_type: "entrada", quantity: 10 },
      { product_id: 1, movement_type: "salida", quantity: 3 },
      { product_id: 1, movement_type: "devolucion", quantity: 2 },
      { product_id: 1, movement_type: "ajuste", quantity: -1 },
      { product_id: 2, movement_type: "entrada", quantity: 4 },
    ]);

    expect(stock.get(1)).toBe(8);
    expect(stock.get(2)).toBe(4);
    expect(stock.get(3) ?? 0).toBe(0);
  });
});
