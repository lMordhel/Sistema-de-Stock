import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ALL_MOVEMENTS_LIMIT,
  dashboardSummary,
  errorMessage,
  listMovements,
  listProducts,
} from "../lib/api";
import { formatMoney } from "../lib/format";
import { calculateStockByProduct, movementLabel } from "../lib/movement";
import type {
  DashboardSummary,
  Product,
  StockMovement,
} from "../lib/types";
import { EmptyState, ErrorBanner, LoadingState } from "../components/Feedback";

const LOW_STOCK_THRESHOLD = 5;

export function DashboardView() {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [products, setProducts] = useState<Product[]>([]);
  const [movements, setMovements] = useState<StockMovement[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const [summaryData, productsData, movementsData] = await Promise.all([
        dashboardSummary(),
        listProducts(),
        listMovements(undefined, ALL_MOVEMENTS_LIMIT),
      ]);
      setSummary(summaryData);
      setProducts(productsData);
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

  const stockByProduct = useMemo(
    () => calculateStockByProduct(movements),
    [movements],
  );

  const productNames = useMemo(
    () => new Map(products.map((product) => [product.id, product.name])),
    [products],
  );

  const lowStockProducts = useMemo(
    () =>
      products
        .map((product) => ({
          product,
          stock: stockByProduct.get(product.id) ?? 0,
        }))
        .filter((item) => item.stock < LOW_STOCK_THRESHOLD)
        .sort(
          (a, b) =>
            a.stock - b.stock || a.product.id - b.product.id,
        ),
    [products, stockByProduct],
  );

  if (loading) {
    return <LoadingState label="Cargando dashboard..." />;
  }

  return (
    <div className="space-y-6">
      <ErrorBanner message={error} />

      {summary && (
        <>
          <section className="grid gap-4 sm:grid-cols-3">
            <div className="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
              <p className="text-sm text-slate-500">Total de productos</p>
              <p className="mt-2 text-3xl font-semibold">
                {summary.total_productos}
              </p>
            </div>
            <div className="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
              <p className="text-sm text-slate-500">Valor del inventario</p>
              <p className="mt-2 text-3xl font-semibold">
                ${formatMoney(summary.valor_inventario_cents)}
              </p>
            </div>
            <div className="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
              <p className="text-sm text-slate-500">Productos con stock bajo</p>
              <p className="mt-2 text-3xl font-semibold text-amber-600">
                {summary.productos_stock_bajo}
              </p>
            </div>
          </section>

          <section className="grid gap-6 lg:grid-cols-2">
            <div className="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
              <h3 className="text-base font-semibold">
                Productos con stock bajo (&lt; {LOW_STOCK_THRESHOLD})
              </h3>
              <p className="mb-4 mt-1 text-xs text-slate-500">
                Incluye productos sin existencias (stock 0).
              </p>
              {lowStockProducts.length === 0 ? (
                <EmptyState message="No hay productos con stock bajo." />
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 text-xs uppercase text-slate-500">
                      <tr>
                        <th className="py-2 pr-3">SKU</th>
                        <th className="py-2 pr-3">Producto</th>
                        <th className="py-2 text-right">Stock</th>
                      </tr>
                    </thead>
                    <tbody>
                      {lowStockProducts.map(({ product, stock }) => (
                        <tr
                          key={product.id}
                          className="border-b border-slate-100 last:border-0"
                        >
                          <td className="py-2 pr-3 font-mono text-xs text-slate-600">
                            {product.sku}
                          </td>
                          <td className="py-2 pr-3">{product.name}</td>
                          <td className="py-2 text-right font-semibold text-amber-700">
                            {stock}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>

            <div className="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
              <h3 className="text-base font-semibold">Últimos movimientos</h3>
              <p className="mb-4 mt-1 text-xs text-slate-500">
                Actividad más reciente del inventario.
              </p>
              {summary.ultimos_movimientos.length === 0 ? (
                <EmptyState message="Todavía no hay movimientos registrados." />
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 text-xs uppercase text-slate-500">
                      <tr>
                        <th className="py-2 pr-3">Fecha</th>
                        <th className="py-2 pr-3">Producto</th>
                        <th className="py-2 pr-3">Tipo</th>
                        <th className="py-2 text-right">Cantidad</th>
                      </tr>
                    </thead>
                    <tbody>
                      {summary.ultimos_movimientos.map((movement) => (
                        <tr
                          key={movement.id}
                          className="border-b border-slate-100 last:border-0"
                        >
                          <td className="py-2 pr-3 text-xs text-slate-600">
                            {movement.created_at}
                          </td>
                          <td className="py-2 pr-3">
                            {productNames.get(movement.product_id) ??
                              `Producto #${movement.product_id}`}
                          </td>
                          <td className="py-2 pr-3">
                            {movementLabel(movement.movement_type)}
                          </td>
                          <td className="py-2 text-right">
                            {movement.quantity}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </section>
        </>
      )}
    </div>
  );
}
