import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import {
  addVariant,
  createProduct,
  deleteProduct,
  deleteVariant,
  errorMessage,
  listCategories,
  listProducts,
  listVariantsWithStock,
  updateProduct,
  updateVariant,
} from "../lib/api";
import { formatMoney, parseMoneyToCents } from "../lib/format";
import type {
  Category,
  NewVariant,
  Product,
  ProductVariant,
  VariantWithStock,
} from "../lib/types";
import { EmptyState, ErrorBanner, LoadingState } from "../components/Feedback";

interface ProductFormState {
  name: string;
  category_id: string;
  unit: string;
  purchase_price: string;
  sale_price: string;
}

interface VariantFormState {
  size: string;
  color: string;
  sku: string;
  barcode: string;
}

const EMPTY_FORM: ProductFormState = {
  name: "",
  category_id: "",
  unit: "unidad",
  purchase_price: "",
  sale_price: "",
};

const EMPTY_VARIANT_FORM: VariantFormState = {
  size: "",
  color: "",
  sku: "",
  barcode: "",
};

function centsToInput(cents: number): string {
  return (cents / 100).toFixed(2);
}

function toVariantInput(form: VariantFormState): NewVariant {
  return {
    size: form.size.trim() || null,
    color: form.color.trim() || null,
    sku: form.sku.trim(),
    barcode: form.barcode.trim() || null,
  };
}

export function ProductsView() {
  const [products, setProducts] = useState<Product[]>([]);
  const [variants, setVariants] = useState<VariantWithStock[]>([]);
  const [categories, setCategories] = useState<Category[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [formError, setFormError] = useState("");
  const [filter, setFilter] = useState("");
  const [showForm, setShowForm] = useState(false);
  const [editing, setEditing] = useState<Product | null>(null);
  const [form, setForm] = useState<ProductFormState>(EMPTY_FORM);
  const [newVariants, setNewVariants] = useState<VariantFormState[]>([]);
  const [variantEditor, setVariantEditor] = useState<{
    productId: number;
    variant: ProductVariant | null;
  } | null>(null);
  const [variantForm, setVariantForm] =
    useState<VariantFormState>(EMPTY_VARIANT_FORM);
  const [variantFormError, setVariantFormError] = useState("");
  const [variantSubmitting, setVariantSubmitting] = useState(false);
  const [submitting, setSubmitting] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const [productsData, variantsData, categoriesData] = await Promise.all([
        listProducts(),
        listVariantsWithStock(),
        listCategories(),
      ]);
      setProducts(productsData);
      setVariants(variantsData);
      setCategories(categoriesData);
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

  const variantsByProduct = useMemo(() => {
    const map = new Map<number, VariantWithStock[]>();
    for (const variant of variants) {
      const list = map.get(variant.product_id) ?? [];
      list.push(variant);
      map.set(variant.product_id, list);
    }
    return map;
  }, [variants]);

  const filteredProducts = useMemo(() => {
    const query = filter.trim().toLowerCase();
    if (!query) {
      return products;
    }
    return products.filter((product) => {
      if (product.name.toLowerCase().includes(query)) {
        return true;
      }
      const productVariants = variantsByProduct.get(product.id) ?? [];
      return productVariants.some(
        (variant) =>
          variant.sku.toLowerCase().includes(query) ||
          variant.label.toLowerCase().includes(query),
      );
    });
  }, [filter, products, variantsByProduct]);

  function openCreate() {
    setEditing(null);
    setForm(EMPTY_FORM);
    setNewVariants([]);
    setFormError("");
    setShowForm(true);
  }

  function openEdit(product: Product) {
    setEditing(product);
    setForm({
      name: product.name,
      category_id:
        product.category_id !== null ? String(product.category_id) : "",
      unit: product.unit,
      purchase_price: centsToInput(product.purchase_price_cents),
      sale_price: centsToInput(product.sale_price_cents),
    });
    setNewVariants([]);
    setFormError("");
    setShowForm(true);
  }

  function closeForm() {
    setShowForm(false);
    setEditing(null);
    setForm(EMPTY_FORM);
    setNewVariants([]);
    setFormError("");
  }

  function addVariantRow() {
    setNewVariants((rows) => [...rows, EMPTY_VARIANT_FORM]);
  }

  function updateVariantRow(index: number, patch: Partial<VariantFormState>) {
    setNewVariants((rows) =>
      rows.map((row, rowIndex) =>
        rowIndex === index ? { ...row, ...patch } : row,
      ),
    );
  }

  function removeVariantRow(index: number) {
    setNewVariants((rows) => rows.filter((_, rowIndex) => rowIndex !== index));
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

    const baseInput = {
      name: form.name.trim(),
      category_id: form.category_id === "" ? null : Number(form.category_id),
      unit: form.unit.trim(),
      purchase_price_cents: purchaseCents,
      sale_price_cents: saleCents,
      image_path: editing?.image_path ?? null,
    };

    let variantsInput: NewVariant[] = [];
    if (!editing) {
      const filledRows = newVariants.filter(
        (row) =>
          row.size.trim() !== "" ||
          row.color.trim() !== "" ||
          row.sku.trim() !== "" ||
          row.barcode.trim() !== "",
      );
      for (let index = 0; index < filledRows.length; index += 1) {
        if (filledRows[index].sku.trim() === "") {
          setFormError(
            `El SKU de la variante ${index + 1} no puede estar vacío.`,
          );
          return;
        }
      }
      variantsInput = filledRows.map(toVariantInput);
    }

    setSubmitting(true);
    try {
      if (editing) {
        await updateProduct(editing.id, baseInput);
      } else {
        await createProduct({ ...baseInput, variants: variantsInput });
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

  function openAddVariant(productId: number) {
    setVariantEditor({ productId, variant: null });
    setVariantForm(EMPTY_VARIANT_FORM);
    setVariantFormError("");
  }

  function openEditVariant(variant: ProductVariant) {
    setVariantEditor({ productId: variant.product_id, variant });
    setVariantForm({
      size: variant.size ?? "",
      color: variant.color ?? "",
      sku: variant.sku,
      barcode: variant.barcode ?? "",
    });
    setVariantFormError("");
  }

  function closeVariantEditor() {
    setVariantEditor(null);
    setVariantForm(EMPTY_VARIANT_FORM);
    setVariantFormError("");
  }

  async function handleVariantSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!variantEditor) {
      return;
    }
    setVariantFormError("");

    const input = toVariantInput(variantForm);
    if (input.sku === "") {
      setVariantFormError("El SKU de la variante no puede estar vacío.");
      return;
    }

    setVariantSubmitting(true);
    try {
      if (variantEditor.variant) {
        await updateVariant(variantEditor.variant.id, input);
      } else {
        await addVariant(variantEditor.productId, input);
      }
      closeVariantEditor();
      await load();
    } catch (err) {
      setVariantFormError(errorMessage(err));
    } finally {
      setVariantSubmitting(false);
    }
  }

  async function handleDeleteVariant(variant: ProductVariant) {
    if (!window.confirm(`¿Eliminar la variante "${variant.label}"?`)) {
      return;
    }
    setError("");
    try {
      await deleteVariant(variant.id);
      await load();
    } catch (err) {
      setError(errorMessage(err));
    }
  }

  const variantEditorProduct = variantEditor
    ? products.find((product) => product.id === variantEditor.productId) ?? null
    : null;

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
                placeholder="Ej. Camisa Oxford"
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
          </div>

          {!editing && (
            <div className="space-y-3 rounded-lg border border-slate-200 bg-slate-50 p-4">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <h4 className="text-sm font-semibold text-slate-800">
                    Variantes iniciales
                  </h4>
                  <p className="mt-1 text-xs text-slate-500">
                    Talla, color, SKU y código de barras viven en la variante.
                    Si no añade ninguna se creará la variante «Único».
                  </p>
                </div>
                <button
                  type="button"
                  onClick={addVariantRow}
                  className="rounded-md border border-slate-300 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
                >
                  Añadir variante
                </button>
              </div>
              {newVariants.length === 0 ? (
                <p className="text-xs text-slate-500">
                  Sin variantes explícitas: se usará «Único».
                </p>
              ) : (
                <div className="space-y-3">
                  {newVariants.map((row, index) => (
                    <div
                      key={index}
                      className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5"
                    >
                      <label className="block text-sm">
                        <span className="mb-1 block font-medium text-slate-700">
                          Talla
                        </span>
                        <input
                          type="text"
                          value={row.size}
                          onChange={(event) =>
                            updateVariantRow(index, {
                              size: event.target.value,
                            })
                          }
                          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                          placeholder="Ej. S"
                        />
                      </label>
                      <label className="block text-sm">
                        <span className="mb-1 block font-medium text-slate-700">
                          Color
                        </span>
                        <input
                          type="text"
                          value={row.color}
                          onChange={(event) =>
                            updateVariantRow(index, {
                              color: event.target.value,
                            })
                          }
                          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                          placeholder="Ej. Negro"
                        />
                      </label>
                      <label className="block text-sm">
                        <span className="mb-1 block font-medium text-slate-700">
                          SKU
                        </span>
                        <input
                          type="text"
                          value={row.sku}
                          onChange={(event) =>
                            updateVariantRow(index, {
                              sku: event.target.value,
                            })
                          }
                          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                          placeholder="Ej. CAM-S-NEG"
                        />
                      </label>
                      <label className="block text-sm">
                        <span className="mb-1 block font-medium text-slate-700">
                          Código de barras
                        </span>
                        <input
                          type="text"
                          value={row.barcode}
                          onChange={(event) =>
                            updateVariantRow(index, {
                              barcode: event.target.value,
                            })
                          }
                          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                          placeholder="Opcional"
                        />
                      </label>
                      <div className="flex items-end">
                        <button
                          type="button"
                          onClick={() => removeVariantRow(index)}
                          className="rounded-md border border-red-200 px-3 py-2 text-xs font-medium text-red-700 hover:bg-red-50"
                        >
                          Quitar
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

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

      {variantEditor && (
        <form
          onSubmit={handleVariantSubmit}
          className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <h3 className="text-base font-semibold">
            {variantEditor.variant ? "Editar variante" : "Añadir variante"}
            {variantEditorProduct ? ` · ${variantEditorProduct.name}` : ""}
          </h3>
          <ErrorBanner message={variantFormError} />
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Talla
              </span>
              <input
                type="text"
                value={variantForm.size}
                onChange={(event) =>
                  setVariantForm({ ...variantForm, size: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Ej. S"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Color
              </span>
              <input
                type="text"
                value={variantForm.color}
                onChange={(event) =>
                  setVariantForm({ ...variantForm, color: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Ej. Negro"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                SKU
              </span>
              <input
                type="text"
                value={variantForm.sku}
                onChange={(event) =>
                  setVariantForm({ ...variantForm, sku: event.target.value })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Ej. CAM-S-NEG"
              />
            </label>
            <label className="block text-sm">
              <span className="mb-1 block font-medium text-slate-700">
                Código de barras
              </span>
              <input
                type="text"
                value={variantForm.barcode}
                onChange={(event) =>
                  setVariantForm({
                    ...variantForm,
                    barcode: event.target.value,
                  })
                }
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-blue-500 focus:outline-none"
                placeholder="Opcional"
              />
            </label>
          </div>
          <div className="flex gap-2">
            <button
              type="submit"
              disabled={variantSubmitting}
              className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
            >
              {variantSubmitting ? "Guardando..." : "Guardar"}
            </button>
            <button
              type="button"
              onClick={closeVariantEditor}
              disabled={variantSubmitting}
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
                <th className="px-4 py-3">Producto</th>
                <th className="px-4 py-3">Categoría</th>
                <th className="px-4 py-3 text-right">Compra</th>
                <th className="px-4 py-3 text-right">Venta</th>
                <th className="px-4 py-3">Variantes</th>
                <th className="px-4 py-3 text-right">Acciones</th>
              </tr>
            </thead>
            <tbody>
              {filteredProducts.map((product) => {
                const productVariants =
                  variantsByProduct.get(product.id) ?? [];
                return (
                  <tr
                    key={product.id}
                    className="border-b border-slate-100 align-top last:border-0"
                  >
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
                    <td className="px-4 py-3">
                      {productVariants.length === 0 ? (
                        <p className="text-xs text-slate-500">Sin variantes.</p>
                      ) : (
                        <ul className="space-y-2">
                          {productVariants.map((variant) => (
                            <li
                              key={variant.id}
                              className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-slate-200 px-2 py-1.5"
                            >
                              <div className="min-w-0">
                                <p className="text-xs font-medium text-slate-800">
                                  {variant.label}{" "}
                                  <span className="font-mono text-slate-500">
                                    {variant.sku}
                                  </span>
                                </p>
                                <p className="text-xs text-slate-500">
                                  Stock:{" "}
                                  <span className="font-semibold text-slate-700">
                                    {variant.stock_quantity}
                                  </span>{" "}
                                  {product.unit}
                                  {variant.barcode
                                    ? ` · ${variant.barcode}`
                                    : ""}
                                </p>
                              </div>
                              <div className="flex gap-1.5">
                                <button
                                  type="button"
                                  onClick={() => openEditVariant(variant)}
                                  className="rounded-md border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
                                >
                                  Editar
                                </button>
                                <button
                                  type="button"
                                  onClick={() =>
                                    void handleDeleteVariant(variant)
                                  }
                                  className="rounded-md border border-red-200 px-2 py-1 text-xs font-medium text-red-700 hover:bg-red-50"
                                >
                                  Eliminar
                                </button>
                              </div>
                            </li>
                          ))}
                        </ul>
                      )}
                      <button
                        type="button"
                        onClick={() => openAddVariant(product.id)}
                        className="mt-2 rounded-md border border-slate-300 px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
                      >
                        Añadir variante
                      </button>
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
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
