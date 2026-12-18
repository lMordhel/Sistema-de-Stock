import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import {
  errorMessage,
  listMovements,
  listProducts,
  listVariantsWithStock,
  registerMovement,
} from "../lib/api";
import { MOVEMENT_TYPES, movementLabel } from "../lib/movement";
import { parseIntegerQuantity } from "../lib/quantity";
import type {
  MovementType,
  Product,
  StockMovement,
  VariantWithStock,
} from "../lib/types";
import { EmptyState, ErrorBanner, LoadingState } from "../components/Feedback";

const HISTORY_LIMIT = 200;

export function InventoryView() {
  const [products, setProducts] = useState<Product[]>([]);
  const [variants, setVariants] = useState<VariantWithStock[]>([]);
  const [movements, setMovements] = useState<StockMovement[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [formError, setFormError] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [productId, setProductId] = useState("");
  const [variantId, setVariantId] = useState("");
  const [movementType, setMovementType] = useState<MovementType>("entrada");
  const [quantity, setQuantity] = useState("");
  const [reference, setReference] = useState("");
  const [note, setNote] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const [productsData, variantsData, movementsData] = await Promise.all([
        listProducts(),
        listVariantsWithStock(),
        listMovements(undefined, undefined, HISTORY_LIMIT),
      ]);
      setProducts(productsData);
      setVariants(variantsData);
      setMovements(movementsData);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const productVariants = useMemo(() => {
    if (productId === "") {
      return [];
    }
    const selected = Number(productId);
    return variants.filter((variant) => variant.product_id === selected);
  }, [productId, variants]);

  function handleProductChange(nextProductId: string) {
    setProductId(nextProductId);
    setVariantId("");
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setFormError("");

    if (productId === "") {
      setFormError("Seleccione un producto.");
      return;
    }
    if (variantId === "") {
      setFormError("Seleccione una variante.");
      return;
    }
    const parsedQuantity = parseIntegerQuantity(quantity, movementType);
    if (!parsedQuantity.ok) {
      setFormError(parsedQuantity.error);
      return;
    }

    setSubmitting(true);
    try {
      await registerMovement({
        variant_id: Number(variantId),
        movement_type: movementType,
        quantity: parsedQuantity.value,
        reference: reference.trim() || null,
        note: note.trim() || null,
      });
      setQuantity("");
      setReference("");
      setNote("");
      await load();
    } catch (err) {
      setFormError(errorMessage(err));
    } finally {
      setSubmitting(false);
    }
  }

  if (loading && products.length === 0 && movements.length === 0) {
    return <LoadingState label="Cargando inventario..." />;
  }

  return (
    <div className="space-y-6">
      <ErrorBanner message={error} />

      <form
        onSubmit={handleSubmit}
        className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 shadow-sm"
      >
        <div>
          <h3 className="text-base font-semibold">Registrar movimiento</h3>
          <p className="mt-1 text-xs text-slate-500">
            En un ajuste puede usar una cantidad negativa para descontar
            existencias.
          </p>
        </div>
        <ErrorBanner message={formError} />
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
          <label className="block text-sm">
            <span className="mb-1 block font-medium text-slate-700">
              Producto
            </span>
            <select
              value={productId}
              onChange={(event) => handleProductChange(event.target.value)}
              className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
            >
              <option value="">Seleccione un producto</option>
              {products.map((product) => (
                <option key={product.id} value={product.id}>
                  {product.name}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm">
            <span className="mb-1 block font-medium text-slate-700">
              Variante
            </span>
            <select
              value={variantId}
              onChange={(event) => setVariantId(event.target.value)}
              disabled={productId === ""}
              className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-blue-500 focus:outline-none disabled:bg-slate-50 disabled:text-slate-400"
            >
              <option value="">
                {productId === ""
                  ? "Seleccione un producto"
                  : productVariants.length === 0
                    ? "Sin variantes"
                    : "Seleccione una variante"}
              </option>
              {productVariants.map((variant) => (
                <option key={variant.id} value={variant.id}>
                  {variant.label} — {variant.sku} (stock:{" "}
                  {variant.stock_quantity})
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm">
            <span className="mb-1 block font-medium text-slate-700">Tipo</span>
            <select
              value={movementType}
              onChange={(event) =>
                setMovementType(event.target.value as MovementType)
              }
              className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
            >
              {MOVEMENT_TYPES.map((type) => (
                <option key={type} value={type}>
                  {movementLabel(type)}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm">
            <span className="mb-1 block font-medium text-slate-700">
              Cantidad
            </span>
            <input
              type="number"
              step={1}
              min={movementType === "ajuste" ? undefined : 1}
              value={quantity}
              onChange={(event) => setQuantity(event.target.value)}
              className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
              placeholder="Ej. 10"
            />
          </label>
          <label className="block text-sm">
            <span className="mb-1 block font-medium text-slate-700">
              Referencia
            </span>
            <input
              type="text"
              value={reference}
              onChange={(event) => setReference(event.target.value)}
              className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
              placeholder="Ej. Factura 001"
            />
          </label>
          <label className="block text-sm lg:col-span-5">
            <span className="mb-1 block font-medium text-slate-700">Nota</span>
            <input
              type="text"
              value={note}
              onChange={(event) => setNote(event.target.value)}
              className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
              placeholder="Opcional"
            />
          </label>
        </div>
        <button
          type="submit"
          disabled={submitting}
          className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
        >
          {submitting ? "Registrando..." : "Registrar movimiento"}
        </button>
      </form>

      <div>
        <h3 className="mb-3 text-base font-semibold">Historial de movimientos</h3>
        {movements.length === 0 ? (
          <EmptyState message="Todavía no hay movimientos registrados." />
        ) : (
          <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white shadow-sm">
            <table className="w-full text-left text-sm">
              <thead className="border-b border-slate-200 text-xs uppercase text-slate-500">
                <tr>
                  <th className="px-4 py-3">Fecha</th>
                  <th className="px-4 py-3">Producto</th>
                  <th className="px-4 py-3">Variante</th>
                  <th className="px-4 py-3">Tipo</th>
                  <th className="px-4 py-3 text-right">Cantidad</th>
                  <th className="px-4 py-3">Referencia</th>
                  <th className="px-4 py-3">Nota</th>
                </tr>
              </thead>
              <tbody>
                {movements.map((movement) => (
                  <tr
                    key={movement.id}
                    className="border-b border-slate-100 last:border-0"
                  >
                    <td className="px-4 py-3 text-xs text-slate-600">
                      {movement.created_at}
                    </td>
                    <td className="px-4 py-3 font-medium">
                      {movement.product_name}
                    </td>
                    <td className="px-4 py-3 text-slate-600">
                      {movement.variant_label}
                    </td>
                    <td className="px-4 py-3">
                      {movementLabel(movement.movement_type)}
                    </td>
                    <td className="px-4 py-3 text-right">
                      {movement.quantity}
                    </td>
                    <td className="px-4 py-3 text-slate-600">
                      {movement.reference || "—"}
                    </td>
                    <td className="px-4 py-3 text-slate-600">
                      {movement.note || "—"}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
