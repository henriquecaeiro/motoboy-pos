import { AlertTriangle, BadgeDollarSign, BrainCircuit, PackageCheck, ReceiptText, ShoppingBag } from "lucide-react";
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { MetricCard } from "../../components/MetricCard";
import { EmptyState, ErrorState, LoadingState } from "../../components/StatusMessage";
import logoUrl from "../../assets/brand/caixa-motoboy-logo.png";
import { useAsyncData } from "../../hooks/useAsyncData";
import { api } from "../../lib/api";
import { formatCurrency, formatDateTime, paymentMethodLabels } from "../../utils/formatters";

interface DashboardPageProps {
  onNavigate: (view: "dashboard" | "products" | "sales" | "stock" | "motostock") => void;
}

export function DashboardPage({ onNavigate }: DashboardPageProps) {
  const { data, loading, error, reload } = useAsyncData(() => api.getDashboardMetrics(), []);
  const motostockSync = useAsyncData(() => api.getMotoStockSyncStatus(), []);

  if (loading) {
    return <LoadingState title="Carregando painel da loja..." />;
  }

  if (error || !data) {
    return <ErrorState title="Nao foi possivel carregar o painel" description={error || "Erro desconhecido"} />;
  }

  return (
    <section className="page">
      <div className="dashboard-brand-strip">
        <img src={logoUrl} alt="Loja do Motoboy SD" />
        <p>Controle suas vendas, produtos e estoque em um so lugar.</p>
      </div>

      <div className="page-title-row">
        <div>
          <h2>Painel da loja</h2>
          <p>Visao operacional para caixa, estoque e faturamento do dia.</p>
        </div>
        <button className="primary-button" type="button" onClick={() => onNavigate("sales")}>
          <ShoppingBag size={18} />
          Nova Venda
        </button>
      </div>

      <div className="metric-grid">
        <MetricCard
          label="Vendas hoje"
          value={String(data.today_sales_count)}
          detail="Cupons finalizados"
          icon={<ReceiptText size={22} />}
        />
        <MetricCard
          label="Faturamento hoje"
          value={formatCurrency(data.today_revenue)}
          detail="Receita bruta do dia"
          icon={<BadgeDollarSign size={22} />}
          tone="green"
        />
        <MetricCard
          label="Produtos ativos"
          value={String(data.product_count)}
          detail="Catalogo disponivel"
          icon={<PackageCheck size={22} />}
        />
        <MetricCard
          label="Estoque baixo"
          value={String(data.low_stock_count)}
          detail="Itens exigem reposicao"
          icon={<AlertTriangle size={22} />}
          tone="red"
        />
      </div>

      <article className="panel integration-dashboard-card">
        <div className="panel-header">
          <div>
            <h3><BrainCircuit size={18} /> MotoStock AI</h3>
            <span>Previsões e recomendações consultivas sem afetar o caixa local.</span>
          </div>
          <button className="ghost-button" type="button" onClick={() => onNavigate("motostock")}>
            Abrir workspace
          </button>
        </div>
        {motostockSync.error ? (
          <span className="hint">Status da integração local indisponível; o painel continua funcionando.</span>
        ) : (
          <div className="dashboard-integration-metrics">
            <span>Eventos pendentes <strong>{(motostockSync.data?.pending_sales || 0) + (motostockSync.data?.pending_inventory_snapshots || 0)}</strong></span>
            <span>Bloqueados <strong>{motostockSync.data?.blocked || 0}</strong></span>
            <span>Falhos <strong>{motostockSync.data?.failed || 0}</strong></span>
            <span>Último sync <strong>{motostockSync.data?.last_sync_at ? formatDateTime(motostockSync.data.last_sync_at) : "Ainda não"}</strong></span>
          </div>
        )}
      </article>

      <div className="dashboard-grid">
        <article className="panel wide">
          <div className="panel-header">
            <div>
              <h3>Produtos mais vendidos</h3>
              <span>Ranking por quantidade vendida</span>
            </div>
            <button className="ghost-button" type="button" onClick={reload}>
              Atualizar
            </button>
          </div>
          {data.top_products.length === 0 ? (
            <EmptyState title="Ainda nao ha vendas" description="Finalize uma venda para gerar o ranking." />
          ) : (
            <div className="chart-wrap">
              <ResponsiveContainer width="100%" height={280}>
                <BarChart data={data.top_products}>
                  <CartesianGrid strokeDasharray="3 3" stroke="#2d3037" />
                  <XAxis dataKey="name" tick={{ fill: "#c7cad1", fontSize: 12 }} interval={0} height={70} />
                  <YAxis tick={{ fill: "#c7cad1", fontSize: 12 }} />
                  <Tooltip
                    cursor={{ fill: "rgba(245, 184, 61, 0.08)" }}
                    contentStyle={{ background: "#14161b", border: "1px solid #343841", color: "#f4f4f5" }}
                    formatter={(value, name) => [value, name === "quantity_sold" ? "Unidades" : "Receita"]}
                  />
                  <Bar dataKey="quantity_sold" fill="#f5b83d" radius={[6, 6, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          )}
        </article>

        <article className="panel">
          <div className="panel-header">
            <div>
              <h3>Alertas de estoque</h3>
              <span>Produtos no limite minimo</span>
            </div>
          </div>
          {data.low_stock_products.length === 0 ? (
            <EmptyState title="Estoque saudavel" description="Nenhum produto abaixo do minimo." />
          ) : (
            <div className="compact-list">
              {data.low_stock_products.map((product) => (
                <button key={product.id} type="button" onClick={() => onNavigate("stock")}>
                  <strong>{product.name}</strong>
                  <span>
                    {product.stock_quantity} un. / minimo {product.minimum_stock}
                  </span>
                </button>
              ))}
            </div>
          )}
        </article>

        <article className="panel wide">
          <div className="panel-header">
            <div>
              <h3>Vendas recentes</h3>
              <span>Ultimas transacoes registradas</span>
            </div>
          </div>
          {data.recent_sales.length === 0 ? (
            <EmptyState title="Sem vendas registradas" description="Use a tela Caixa para iniciar o historico." />
          ) : (
            <table className="data-table">
              <thead>
                <tr>
                  <th>Venda</th>
                  <th>Pagamento</th>
                  <th>Data</th>
                  <th className="right">Total</th>
                </tr>
              </thead>
              <tbody>
                {data.recent_sales.map((sale) => (
                  <tr key={sale.id}>
                    <td>{sale.sale_number}</td>
                    <td>{paymentMethodLabels[sale.payment_method]}</td>
                    <td>{formatDateTime(sale.created_at)}</td>
                    <td className="right">{formatCurrency(sale.total)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </article>
      </div>
    </section>
  );
}
