import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import {
  ALL_MOVEMENTS_LIMIT,
  createProduct,
  deleteProduct,
  errorMessage,
  listCategories,
  listMovements,
  listProducts,
  updateProduct,
} from "../lib/api";
import { formatMoney, parseMoneyToCents } from "../lib/format";
import { calculateStockByProduct } from "../lib/movement";
import type { Category, Product } from "../lib/types";
import { EmptyState, ErrorBanner, LoadingState } from "../components/Feedback";

interface ProductFormState {
  sku: string;
  barcode: string;
  name: string;
  category_id: string;
  unit: string;
  purchase_price: string;
  sale_price: string;
}

const EMPTY_FORM: ProductFormState = {
  sku: "",
  barcode: "",
  name: "",
  category_id: "",
  unit: "unidad",
  purchase_price: "",
  sale_price: "",
};

function centsToInput(cents: number): string {
  return (cents / 100).toFixed(2);
}

export function ProductsView() {
  const [products, setProducts] = useState<Product[]>([]);
  const [categories, setCategories] = useState<Category[]>([]);
  const [stockByProduct, setStockByProduct] = useState<Map<number, number>>(
    new Map(),
  );
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [formError, setFormError] = useState("");
  const [filter, setFilter] = useState("");
  const [showForm, setShowForm] = useState(false);
  const [editing, setEditing] = useState<Product | null>(null);
  const [form, setForm] = useState<ProductFormState>(EMPTY_FORM);
  const [submitting, setSubmitting] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const [productsData, categoriesData, movementsData] = await Promise.all([
        listProducts(),
        listCategories(),
        listMovements(undefined, ALL_MOVEMENTS_LIMIT),
      ]);
      setProducts(productsData);
      setCategories(categoriesData);
      setStockByProduct(calculateStockByProduct(movementsData));
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const categoryNames = useMemo(
    () => new Map(categories.map((category) => [category.id, category.name])),
    [categories],
  );

  const filteredProducts = useMemo(() => {
    const query = filter.trim().toLowerCase();
    if (!query) {
      return products;
    }
    return products.filter(
      (product) =>
        product.name.toLowerCase().includes(query) ||
        product.sku.toLowerCase().includes(query),
    );
  }, [filter, products]);

  function openCreate() {
    setEditing(null);
    setForm(EMPTY_FORM);
    setFormError("");
    setShowForm(true);
  }

  function openEdit(product: Product) {
    setEditing(product);
    setForm({
      sku: product.sku,
      barcode: product.barcode ?? "",
      name: product.name,
      category_id:
        product.category_id !== null ? String(product.category_id) : "",
      unit: product.unit,
      purchase_price: centsToInput(product.purchase_price_cents),
      sale_price: centsToInput(product.sale_price_cents),
    });
    setFormError("");
    setShowForm(true);
  }

  function closeForm() {
    setShowForm(false);
    setEditing(null);
    setForm(EMPTY_FORM);
    setFormError("");
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setFormError("");

    const purchaseCents = parseMoneyToCents(form.purchase_price);
    const saleCents = parseMoneyToCents(form.sale_price);
    if (Number.isNaN(purchaseCents)) {
      setFormError("El precio de compra no es un número válido.");
      return;
    }
    if (Number.isNaN(saleCents)) {
      setFormError("El precio de venta no es un número válido.");
      return;
    }

    const input = {
      sku: form.sku.trim(),
      barcode: form.barcode.trim() || null,
      name: form.name.trim(),
      category_id: form.category_id === "" ? null : Number(form.category_id),
      unit: form.unit.trim(),
      purchase_price_cents: purchaseCents,
      sale_price_cents: saleCents,
      image_path: editing?.image_path ?? null,
    };

    setSubmitting(true);
    try {
      if (editing) {
        await updateProduct(editing.id, input);
      } else {
        await createProduct(input);
      }
      closeForm();
      await load();
    } catch (err) {
      setFormError(errorMessage(err));
    } finally {
      setSubmitting(false);
    }
  }

  async function handleDelete(product: Product) {
    if (!window.confirm(`¿Eliminar el producto "${product.name}"?`)) {
      return;
    }
    setError("");
    try {
      await deleteProduct(product.id);
      await load();
    } catch (err) {
      setError(errorMessage(err));
    }
  }

  if (loading && products.length === 0) {
    return <LoadingState label="Cargando productos..." />;
  }

  return (
    <div className="space-y-4">
      <ErrorBanner message={error} />

      <div className="flex flex-wrap items-center justify-between gap-3">
        <input
          type="search"
          value={filter}
          onChange={(event) => setFilter(event.target.value)}
          placeholder="Filtrar por nombre o SKU..."
          aria-label="Filtrar productos"
          className="w-full max-w-xs rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
        />
        <button
          type="button"
          onClick={openCreate}
          className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700"
        >
          Nuevo producto
        </button>
      </div>

      {showForm && (
        <form
          onSubmit={handleSubmit}
          className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <h3 className="text-base font-semibold">
            {editing ? "Editar producto" : "Nuevo producto"}
          </h3>
          <ErrorBanner message={formError} />
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">SKU</span>
              <input
                type="text"
                value={form.sku}
                onChange={(event) =>
                  setForm({ ...form, sku: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Ej. BEB-001"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Nombre
              </span>
              <input
                type="text"
                value={form.name}
                onChange={(event) =>
                  setForm({ ...form, name: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Ej. Agua mineral 500ml"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Categoría
              </span>
              <select
                value={form.category_id}
                onChange={(event) =>
                  setForm({ ...form, category_id: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
              >
                <option value="">Sin categoría</option>
                {categories.map((category) => (
                  <option key={category.id} value={category.id}>
                    {category.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Unidad
              </span>
              <input
                type="text"
                value={form.unit}
                onChange={(event) =>
                  setForm({ ...form, unit: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Ej. unidad, caja, kg"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Precio de compra ($)
              </span>
              <input
                type="number"
                step="0.01"
                min="0"
                value={form.purchase_price}
                onChange={(event) =>
                  setForm({ ...form, purchase_price: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="0,00"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Precio de venta ($)
              </span>
              <input
                type="number"
                step="0.01"
                min="0"
                value={form.sale_price}
                onChange={(event) =>
                  setForm({ ...form, sale_price: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="0,00"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Código de barras
              </span>
              <input
                type="text"
                value={form.barcode}
                onChange={(event) =>
                  setForm({ ...form, barcode: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Opcional"
              />
            </label>
          </div>
          <div className="flex gap-2">
            <button
              type="submit"
              disabled={submitting}
              className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
            >
              {submitting ? "Guardando..." : "Guardar"}
            </button>
            <button
              type="button"
              onClick={closeForm}
              disabled={submitting}
              className="rounded-lg border border-slate-300 px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-50"
            >
              Cancelar
            </button>
          </div>
        </form>
      )}

      {products.length === 0 ? (
        <EmptyState message="No hay productos registrados." />
      ) : filteredProducts.length === 0 ? (
        <EmptyState message="No hay productos que coincidan con el filtro." />
      ) : (
        <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white shadow-sm">
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs uppercase text-slate-500">
              <tr>
                <th className="px-4 py-3">SKU</th>
                <th className="px-4 py-3">Nombre</th>
                <th className="px-4 py-3">Categoría</th>
                <th className="px-4 py-3 text-right">Compra</th>
                <th className="px-4 py-3 text-right">Venta</th>
                <th className="px-4 py-3 text-right">Stock</th>
                <th className="px-4 py-3 text-right">Acciones</th>
              </tr>
            </thead>
            <tbody>
              {filteredProducts.map((product) => (
                <tr
                  key={product.id}
                  className="border-b border-slate-100 last:border-0"
                >
                  <td className="px-4 py-3 font-mono text-xs text-slate-600">
                    {product.sku}
                  </td>
                  <td className="px-4 py-3 font-medium">{product.name}</td>
                  <td className="px-4 py-3 text-slate-600">
                    {product.category_id !== null
                      ? categoryNames.get(product.category_id) ?? "—"
                      : "—"}
                  </td>
                  <td className="px-4 py-3 text-right">
                    ${formatMoney(product.purchase_price_cents)}
                  </td>
                  <td className="px-4 py-3 text-right">
                    ${formatMoney(product.sale_price_cents)}
                  </td>
                  <td className="px-4 py-3 text-right font-semibold">
                    {stockByProduct.get(product.id) ?? 0} {product.unit}
                  </td>
                  <td className="px-4 py-3 text-right">
                    <div className="flex justify-end gap-2">
                      <button
                        type="button"
                        onClick={() => openEdit(product)}
                        className="rounded-md border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
                      >
                        Editar
                      </button>
                      <button
                        type="button"
                        onClick={() => void handleDelete(product)}
                        className="rounded-md border border-red-200 px-3 py-1.5 text-xs font-medium text-red-700 hover:bg-red-50"
                      >
                        Eliminar
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
