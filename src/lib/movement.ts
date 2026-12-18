import type { MovementType, StockMovement } from "./types";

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

/**
 * Derive current stock per product from the movement history.
 */
export function calculateStockByProduct(
  movements: ReadonlyArray<
    Pick<StockMovement, "product_id" | "movement_type" | "quantity">
  >,
): Map<number, number> {
  const stock = new Map<number, number>();
  for (const movement of movements) {
    const current = stock.get(movement.product_id) ?? 0;
    stock.set(
      movement.product_id,
      current + movementDelta(movement.movement_type, movement.quantity),
    );
  }
  return stock;
}
