import * as React from "react";
import { BarChart3, Boxes, BrainCircuit, LayoutDashboard, Package, ShoppingCart } from "lucide-react";
import appIconUrl from "../assets/brand/caixa-motoboy-icon.png";
import logoUrl from "../assets/brand/caixa-motoboy-logo.png";
import { DashboardPage } from "../features/dashboard/DashboardPage";
import { ProductsPage } from "../features/products/ProductsPage";
import { SalesPage } from "../features/sales/SalesPage";
import { StockPage } from "../features/stock/StockPage";
import { MotoStockPage } from "../features/motostock/MotoStockPage";

type View = "dashboard" | "products" | "sales" | "stock" | "motostock";

const navigation: Array<{ id: View; label: string; icon: React.ElementType }> = [
  { id: "dashboard", label: "Painel", icon: LayoutDashboard },
  { id: "sales", label: "Caixa", icon: ShoppingCart },
  { id: "products", label: "Produtos", icon: Package },
  { id: "stock", label: "Estoque", icon: Boxes },
  { id: "motostock", label: "MotoStock AI", icon: BrainCircuit }
];

export function App() {
  const [activeView, setActiveView] = React.useState<View>("dashboard");

  const pages: Record<View, React.ReactNode> = {
    dashboard: <DashboardPage onNavigate={setActiveView} />,
    products: <ProductsPage />,
    sales: <SalesPage />,
    stock: <StockPage />,
    motostock: <MotoStockPage onNavigate={setActiveView} />
  };

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <img className="brand-icon" src={appIconUrl} alt="" aria-hidden="true" />
          <div>
            <img className="brand-logo" src={logoUrl} alt="Loja do Motoboy SD" />
            <span>Sistema de caixa e estoque</span>
          </div>
        </div>

        <nav className="nav-list" aria-label="Navegacao principal">
          {navigation.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.id}
                type="button"
                className={activeView === item.id ? "active" : ""}
                onClick={() => setActiveView(item.id)}
              >
                <Icon size={19} />
                {item.label}
              </button>
            );
          })}
        </nav>

        <div className="sidebar-footer">
          <BarChart3 size={18} />
          <span>Gestao local e offline para o dia a dia da loja</span>
        </div>
      </aside>

      <main className="main-panel">
        <header className="topbar">
          <div className="topbar-brand">
            <img className="topbar-logo" src={logoUrl} alt="" aria-hidden="true" />
            <div>
              <span className="eyebrow">Sistema local de caixa e estoque</span>
              <h1>Loja do Motoboy SD</h1>
            </div>
          </div>
          <div className="status-pill">
            <img src={appIconUrl} alt="" aria-hidden="true" />
            Caixa offline
          </div>
        </header>
        {pages[activeView]}
      </main>
    </div>
  );
}
