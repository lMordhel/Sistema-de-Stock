import type { MovementType } from "./types";

export const MOVEMENT_TYPES: MovementType[] = [
  "entrada",
  "salida",
  "ajuste",
  "devolucion",
];

const MOVEMENT_LABELS: Record<MovementType, string> = {
  entrada: "Entrada",
  salida: "Salida",
  ajuste: "Ajuste",
  devolucion: "Devolución",
};

export function movementLabel(type: MovementType): string {
  return MOVEMENT_LABELS[type] ?? type;
}

/**
 * Signed contribution of a movement to the product stock. `salida` subtracts
 * its quantity; `entrada` and `devolucion` add it; `ajuste` uses its signed
 * quantity directly.
 */
export function movementDelta(type: MovementType, quantity: number): number {
  return type === "salida" ? -quantity : quantity;
}
