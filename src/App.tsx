import { useState } from "react";
import { Layout, type ViewKey } from "./components/Layout";
import { DashboardView } from "./views/DashboardView";
import { ProductsView } from "./views/ProductsView";
import { CategoriesView } from "./views/CategoriesView";
import { InventoryView } from "./views/InventoryView";

function App() {
  const [view, setView] = useState<ViewKey>("dashboard");

  return (
    <Layout current={view} onNavigate={setView}>
      {view === "dashboard" && <DashboardView />}
      {view === "productos" && <ProductsView />}
      {view === "categorias" && <CategoriesView />}
      {view === "inventario" && <InventoryView />}
    </Layout>
  );
}

export default App;
