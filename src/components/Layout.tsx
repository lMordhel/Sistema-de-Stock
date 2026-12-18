import type { ReactNode } from "react";

export type ViewKey = "dashboard" | "productos" | "categorias" | "inventario";

const NAV_ITEMS: { key: ViewKey; label: string }[] = [
  { key: "dashboard", label: "Dashboard" },
  { key: "productos", label: "Productos" },
  { key: "categorias", label: "Categorías" },
  { key: "inventario", label: "Inventario" },
];

const VIEW_DESCRIPTIONS: Record<ViewKey, string> = {
  dashboard: "Resumen del catálogo, valor del inventario y movimientos recientes",
  productos: "Catálogo de productos, precios y existencias",
  categorias: "Organización del catálogo por categorías",
  inventario: "Registro de entradas, salidas, ajustes y devoluciones",
};

interface LayoutProps {
  current: ViewKey;
  onNavigate: (view: ViewKey) => void;
  children: ReactNode;
}

export function Layout({ current, onNavigate, children }: LayoutProps) {
  const currentLabel =
    NAV_ITEMS.find((item) => item.key === current)?.label ?? "";

  return (
    <div className="flex min-h-screen bg-slate-100 text-slate-900">
      <aside className="flex w-60 shrink-0 flex-col bg-slate-900 text-slate-100">
        <div className="border-b border-slate-800 px-5 py-5">
          <h1 className="text-lg font-semibold tracking-tight">
            Sistema de Stock
          </h1>
          <p className="mt-1 text-xs text-slate-400">Control de inventario</p>
        </div>
        <nav className="flex flex-col gap-1 p-3" aria-label="Navegación principal">
          {NAV_ITEMS.map((item) => {
            const active = item.key === current;
            return (
              <button
                key={item.key}
                type="button"
                onClick={() => onNavigate(item.key)}
                aria-current={active ? "page" : undefined}
                className={`rounded-lg px-3 py-2 text-left text-sm font-medium transition-colors ${
                  active
                    ? "bg-blue-600 text-white"
                    : "text-slate-300 hover:bg-slate-800 hover:text-white"
                }`}
              >
                {item.label}
              </button>
            );
          })}
        </nav>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-slate-200 bg-white px-6 py-4">
          <h2 className="text-xl font-semibold">{currentLabel}</h2>
          <p className="mt-1 text-sm text-slate-500">
            {VIEW_DESCRIPTIONS[current]}
          </p>
        </header>
        <main className="flex-1 p-6">{children}</main>
      </div>
    </div>
  );
}
