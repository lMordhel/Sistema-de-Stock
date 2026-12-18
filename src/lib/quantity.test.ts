import { describe, expect, it } from "vitest";
import { parseIntegerQuantity } from "./quantity";
import type { MovementType } from "./types";

describe("parseIntegerQuantity", () => {
  it("parses a plain integer for every movement type", () => {
    for (const type of [
      "entrada",
      "salida",
      "ajuste",
      "devolucion",
    ] as MovementType[]) {
      expect(parseIntegerQuantity("3", type)).toEqual({ ok: true, value: 3 });
    }
  });

  it("trims surrounding whitespace before parsing", () => {
    expect(parseIntegerQuantity(" 4 ", "entrada")).toEqual({
      ok: true,
      value: 4,
    });
  });

  it("rejects empty and blank input", () => {
    expect(parseIntegerQuantity("", "entrada")).toEqual({
      ok: false,
      error: "La cantidad es obligatoria.",
    });
    expect(parseIntegerQuantity("   ", "entrada")).toEqual({
      ok: false,
      error: "La cantidad es obligatoria.",
    });
  });

  it("rejects zero for entrada, salida and devolucion", () => {
    for (const type of [
      "entrada",
      "salida",
      "devolucion",
    ] as MovementType[]) {
      expect(parseIntegerQuantity("0", type)).toEqual({
        ok: false,
        error: "La cantidad debe ser mayor que cero.",
      });
    }
  });

  it("rejects negative quantities for entrada, salida and devolucion", () => {
    for (const type of [
      "entrada",
      "salida",
      "devolucion",
    ] as MovementType[]) {
      expect(parseIntegerQuantity("-2", type)).toEqual({
        ok: false,
        error: "La cantidad debe ser mayor que cero.",
      });
    }
  });

  it("accepts negative quantities for ajuste and rejects zero", () => {
    expect(parseIntegerQuantity("-2", "ajuste")).toEqual({
      ok: true,
      value: -2,
    });
    expect(parseIntegerQuantity("0", "ajuste")).toEqual({
      ok: false,
      error: "El ajuste no puede ser cero.",
    });
  });

  it("rejects decimals, scientific notation, trailing zeros and non-numbers", () => {
    const error = "La cantidad debe ser un número entero.";
    for (const raw of ["0.3", "1.0", "1e3", "abc"]) {
      expect(parseIntegerQuantity(raw, "entrada")).toEqual({
        ok: false,
        error,
      });
      expect(parseIntegerQuantity(raw, "ajuste")).toEqual({
        ok: false,
        error,
      });
    }
  });
});
