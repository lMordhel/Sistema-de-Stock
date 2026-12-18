import { describe, expect, it } from "vitest";
import { MOVEMENT_TYPES, movementDelta, movementLabel } from "./movement";

describe("MOVEMENT_TYPES", () => {
  it("lists every movement type", () => {
    expect(MOVEMENT_TYPES).toEqual([
      "entrada",
      "salida",
      "ajuste",
      "devolucion",
    ]);
  });
});

describe("movementLabel", () => {
  it("returns a Spanish label for every movement type", () => {
    expect(movementLabel("entrada")).toBe("Entrada");
    expect(movementLabel("salida")).toBe("Salida");
    expect(movementLabel("ajuste")).toBe("Ajuste");
    expect(movementLabel("devolucion")).toBe("Devolución");
  });
});

describe("movementDelta", () => {
  it("subtracts salida and keeps the signed quantity otherwise", () => {
    expect(movementDelta("entrada", 10)).toBe(10);
    expect(movementDelta("salida", 3)).toBe(-3);
    expect(movementDelta("ajuste", -1)).toBe(-1);
    expect(movementDelta("devolucion", 2)).toBe(2);
  });
});
