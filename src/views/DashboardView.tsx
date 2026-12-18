import { useCallback, useEffect, useState } from "react";
import {
  dashboardSummary,
  errorMessage,
  lowStockItems,
} from "../lib/api";
import { formatMoney } from "../lib/format";
import { movementLabel } from "../lib/movement";
import { variantTitle } from "../lib/variant";
import type { DashboardSummary, LowStockItem } from "../lib/types";
import { EmptyState, ErrorBanner, LoadingState } from "../components/Feedback";

const LOW_STOCK_THRESHOLD = 5;

export function DashboardView() {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [lowStock, setLowStock] = useState<LowStockItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const [summaryData, lowStockData] = await Promise.all([
        dashboardSummary(),
        lowStockItems(),
      ]);
      setSummary(summaryData);
      setLowStock(lowStockData);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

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
              <p className="text-sm text-slate-500">
                Variantes con stock bajo
              </p>
              <p className="mt-2 text-3xl font-semibold text-amber-600">
                {summary.productos_stock_bajo}
              </p>
            </div>
          </section>

          <section className="grid gap-6 lg:grid-cols-2">
            <div className="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
              <h3 className="text-base font-semibold">
                Variantes con stock bajo (&lt; {LOW_STOCK_THRESHOLD})
              </h3>
              <p className="mb-4 mt-1 text-xs text-slate-500">
                Incluye variantes sin existencias (stock 0).
              </p>
              {lowStock.length === 0 ? (
                <EmptyState message="No hay variantes con stock bajo." />
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-sm">
                    <thead className="border-b border-slate-200 text-xs uppercase text-slate-500">
                      <tr>
                        <th className="py-2 pr-3">SKU</th>
                        <th className="py-2 pr-3">Producto / variante</th>
                        <th className="py-2 text-right">Stock</th>
                      </tr>
                    </thead>
                    <tbody>
                      {lowStock.map((item) => (
                        <tr
                          key={item.variant_id}
                          className="border-b border-slate-100 last:border-0"
                        >
                          <td className="py-2 pr-3 font-mono text-xs text-slate-600">
                            {item.sku}
                          </td>
                          <td className="py-2 pr-3">
                            {variantTitle(item.product_name, item.label)}
                          </td>
                          <td className="py-2 text-right font-semibold text-amber-700">
                            {item.quantity}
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
                        <th className="py-2 pr-3">Producto / variante</th>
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
                            {variantTitle(
                              movement.product_name,
                              movement.variant_label,
                            )}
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
