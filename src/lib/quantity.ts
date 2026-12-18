import type { MovementType } from "./types";

export type ParseIntegerQuantityResult =
  | { ok: true; value: number }
  | { ok: false; error: string };

const INTEGER_PATTERN = /^[+-]?\d+$/;

/**
 * Parse and validate a stock movement quantity from the form input.
 *
 * Only plain base-10 integers are accepted: decimals (`"0.3"`), trailing
 * decimal zeros (`"1.0"`) and scientific notation (`"1e3"`) are rejected
 * rather than normalized. `entrada`, `salida` and `devolucion` require a
 * positive quantity; `ajuste` accepts negative values but not zero.
 */
export function parseIntegerQuantity(
  raw: string,
  movementType: MovementType,
): ParseIntegerQuantityResult {
  const trimmed = raw.trim();
  if (trimmed === "") {
    return { ok: false, error: "La cantidad es obligatoria." };
  }
  if (!INTEGER_PATTERN.test(trimmed)) {
    return {
      ok: false,
      error: "La cantidad debe ser un número entero.",
    };
  }
  const value = Number(trimmed);
  if (!Number.isSafeInteger(value)) {
    return {
      ok: false,
      error: "La cantidad debe ser un número entero.",
    };
  }
  if (movementType === "ajuste") {
    if (value === 0) {
      return { ok: false, error: "El ajuste no puede ser cero." };
    }
    return { ok: true, value };
  }
  if (value <= 0) {
    return { ok: false, error: "La cantidad debe ser mayor que cero." };
  }
  return { ok: true, value };
}
