import {
  AlertTriangle,
  BrainCircuit,
  CheckCircle2,
  CloudOff,
  Database,
  RefreshCw,
  Send,
  Settings2,
  ShieldAlert,
  Sparkles,
  Wifi,
  XCircle
} from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  CartesianGrid,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis
} from "recharts";
import { EmptyState, ErrorState, LoadingState } from "../../components/StatusMessage";
import { api } from "../../lib/api";
import type { Product } from "../../types/domain";
import type {
  MotoStockAssistantResponse,
  MotoStockBackfillResult,
  MotoStockConnectionStatus,
  MotoStockPrediction,
  MotoStockProductCatalog,
  MotoStockProductMapping,
  MotoStockRecommendationSummary,
  MotoStockRecommendationsResponse,
  MotoStockSettings,
  MotoStockSyncResult,
  MotoStockSyncStatus
} from "../../types/motostock";
import { formatDateTime } from "../../utils/formatters";

function errorText(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  if (typeof error === "string") {
    return error;
  }
  try {
    return JSON.stringify(error);
  } catch {
    return "Erro inesperado.";
  }
}

function statusLabel(status: string): string {
  const labels: Record<string, string> = {
    critical: "Crítico",
    warning: "Atenção",
    healthy: "Saudável",
    overstock: "Excesso"
  };
  return labels[status] || status;
}

function StatusBadge({ status }: { status: string }) {
  return <span className={`badge ${status}`}>{statusLabel(status)}</span>;
}

function Availability({
  available,
  label,
  detail
}: {
  available: boolean;
  label: string;
  detail?: string;
}) {
  return (
    <div className={`integration-status ${available ? "available" : "unavailable"}`}>
      {available ? <CheckCircle2 size={18} /> : <XCircle size={18} />}
      <div>
        <strong>{label}</strong>
        <span>{detail || (available ? "Disponível" : "Indisponível")}</span>
      </div>
    </div>
  );
}

interface MotoStockPageProps {
  onNavigate?: (view: "dashboard" | "products" | "sales" | "stock" | "motostock") => void;
}

export function MotoStockPage({ onNavigate }: MotoStockPageProps) {
  const [loading, setLoading] = useState(true);
  const [localProducts, setLocalProducts] = useState<Product[]>([]);
  const [settings, setSettings] = useState<MotoStockSettings | null>(null);
  const [connection, setConnection] = useState<MotoStockConnectionStatus | null>(null);
  const [catalog, setCatalog] = useState<MotoStockProductCatalog | null>(null);
  const [mappings, setMappings] = useState<MotoStockProductMapping[]>([]);
  const [unmappedProducts, setUnmappedProducts] = useState<Product[]>([]);
  const [syncStatus, setSyncStatus] = useState<MotoStockSyncStatus | null>(null);
  const [recommendations, setRecommendations] = useState<MotoStockRecommendationsResponse | null>(null);
  const [summary, setSummary] = useState<MotoStockRecommendationSummary | null>(null);
  const [prediction, setPrediction] = useState<MotoStockPrediction | null>(null);
  const [assistantResponse, setAssistantResponse] = useState<MotoStockAssistantResponse | null>(null);
  const [assistantMessage, setAssistantMessage] = useState("");
  const [forecastProductId, setForecastProductId] = useState<number | null>(null);
  const [forecastHorizon, setForecastHorizon] = useState(14);
  const [recommendationHorizon, setRecommendationHorizon] = useState(14);
  const [leadTimes, setLeadTimes] = useState<Record<number, string>>({});
  const [pageError, setPageError] = useState<string | null>(null);
  const [actionMessage, setActionMessage] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [assistantLoading, setAssistantLoading] = useState(false);
  const [forecastLoading, setForecastLoading] = useState(false);

  const mappingByProductId = useMemo(
    () => new Map(mappings.map((mapping) => [mapping.local_product_id, mapping])),
    [mappings]
  );

  const mappedProducts = useMemo(
    () => localProducts.filter((product) => mappingByProductId.has(product.id)),
    [localProducts, mappingByProductId]
  );

  const loadWorkspace = useCallback(async () => {
    setLoading(true);
    setPageError(null);
    const results = await Promise.allSettled([
      api.listProducts(),
      api.getMotoStockSettings(),
      api.checkMotoStockConnection(),
      api.getMotoStockCatalog(),
      api.getMotoStockProductMappings(),
      api.getMotoStockUnmappedProducts(),
      api.getMotoStockSyncStatus(),
      api.getMotoStockRecommendations(recommendationHorizon),
      api.getMotoStockRecommendationSummary(recommendationHorizon)
    ]);

    const failures: string[] = [];
    const read = <T,>(index: number, setter: (value: T) => void) => {
      const result = results[index];
      if (result.status === "fulfilled") {
        setter(result.value as T);
      } else {
        failures.push(errorText(result.reason));
      }
    };

    read<Product[]>(0, setLocalProducts);
    read<MotoStockSettings>(1, setSettings);
    read<MotoStockConnectionStatus>(2, setConnection);
    read<MotoStockProductCatalog>(3, setCatalog);
    read<MotoStockProductMapping[]>(4, setMappings);
    read<Product[]>(5, setUnmappedProducts);
    read<MotoStockSyncStatus>(6, setSyncStatus);
    read<MotoStockRecommendationsResponse | null>(7, setRecommendations);
    read<MotoStockRecommendationSummary>(8, setSummary);

    if (failures.length > 0) {
      setPageError("A integração está parcialmente disponível. Os dados locais continuam acessíveis.");
    }
    setLoading(false);
  }, [recommendationHorizon]);

  useEffect(() => {
    void loadWorkspace();
  }, [loadWorkspace]);

  const refreshLocalIntegrationData = async () => {
    const [products, mappingData, unmapped, status] = await Promise.all([
      api.listProducts(),
      api.getMotoStockProductMappings(),
      api.getMotoStockUnmappedProducts(),
      api.getMotoStockSyncStatus()
    ]);
    setLocalProducts(products);
    setMappings(mappingData);
    setUnmappedProducts(unmapped);
    setSyncStatus(status);
  };

  const handleCheckConnection = async () => {
    setBusyAction("connection");
    setActionError(null);
    try {
      setConnection(await api.checkMotoStockConnection());
      setActionMessage("Status da conexão atualizado.");
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setBusyAction(null);
    }
  };

  const handleSaveSettings = async () => {
    if (!settings) return;
    setBusyAction("settings");
    setActionError(null);
    try {
      setSettings(await api.updateMotoStockSettings(settings));
      setActionMessage("Configuração salva localmente.");
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setBusyAction(null);
    }
  };

  const handleMappingChange = async (productId: number, productName: string) => {
    setBusyAction(`mapping-${productId}`);
    setActionError(null);
    try {
      if (!productName) {
        await api.deleteMotoStockProductMapping(productId);
        setActionMessage("Mapping removido; eventos pendentes foram bloqueados.");
      } else {
        const leadTime = Number(leadTimes[productId] || 7);
        await api.saveMotoStockProductMapping({
          local_product_id: productId,
          motostock_product_name: productName,
          supplier_lead_time_days: leadTime
        });
        setActionMessage("Mapping salvo e eventos bloqueados liberados para retry.");
      }
      await refreshLocalIntegrationData();
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setBusyAction(null);
    }
  };

  const handleSync = async (retry: boolean) => {
    setBusyAction(retry ? "retry" : "sync");
    setActionError(null);
    try {
      const result: MotoStockSyncResult = retry
        ? await api.retryMotoStockFailed()
        : await api.syncMotoStockPending();
      await refreshLocalIntegrationData();
      setActionMessage(
        `${result.synced} evento(s) sincronizado(s); ${result.failed} falha(s); ${result.blocked} bloqueado(s).`
      );
      if (result.errors.length > 0) {
        setActionError(result.errors.join(" "));
      }
    } catch (error) {
      setActionError(errorText(error));
      await refreshLocalIntegrationData().catch(() => undefined);
    } finally {
      setBusyAction(null);
    }
  };

  const handleBackfill = async () => {
    setBusyAction("backfill");
    setActionError(null);
    try {
      const result: MotoStockBackfillResult = await api.backfillMotoStockHistory();
      await refreshLocalIntegrationData();
      setActionMessage(`${result.created} evento(s) histórico(s) preparado(s); ${result.blocked} bloqueado(s).`);
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setBusyAction(null);
    }
  };

  const handleRefreshRecommendations = async () => {
    setBusyAction("recommendations");
    setActionError(null);
    try {
      await api.syncMotoStockPending();
      const status = await api.getMotoStockSyncStatus();
      setSyncStatus(status);
      if (status.blocked > 0) {
        throw new Error("Há produtos não mapeados. Resolva os mappings antes de atualizar a análise.");
      }
      await api.refreshMotoStockRecommendations(recommendationHorizon);
      setRecommendations(await api.getMotoStockRecommendations(recommendationHorizon));
      setSummary(await api.getMotoStockRecommendationSummary(recommendationHorizon));
      await refreshLocalIntegrationData();
      setActionMessage("Análise atualizada com as pendências locais.");
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setBusyAction(null);
    }
  };

  const handleForecast = async () => {
    if (forecastProductId === null) return;
    setForecastLoading(true);
    setActionError(null);
    try {
      setPrediction(
        await api.predictMotoStockDemand({
          local_product_id: forecastProductId,
          horizon_days: forecastHorizon
        })
      );
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setForecastLoading(false);
    }
  };

  const handleAssistant = async (message = assistantMessage) => {
    const normalized = message.trim();
    if (!normalized) return;
    setAssistantLoading(true);
    setActionError(null);
    try {
      setAssistantResponse(await api.askMotoStockAssistant(normalized));
      setAssistantMessage(normalized);
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setAssistantLoading(false);
    }
  };

  if (loading) {
    return <LoadingState title="Carregando workspace MotoStock AI..." />;
  }

  const apiAvailable = connection?.api?.status === "ok";
  const modelAvailable = connection?.api?.model_loaded === true;
  const ollamaAvailable = connection?.assistant?.ollama_available === true;
  const chatAvailable = connection?.assistant?.model_available === true;

  return (
    <section className="page motostock-page">
      <div className="page-title-row">
        <div>
          <h2><BrainCircuit size={25} /> MotoStock AI</h2>
          <p>Previsões e recomendações consultivas alimentadas pelo caixa local.</p>
        </div>
        <div className="page-actions">
          <button className="ghost-button" type="button" onClick={() => void loadWorkspace()}>
            <RefreshCw size={17} /> Recarregar
          </button>
          {onNavigate ? (
            <button className="primary-button" type="button" onClick={() => onNavigate("dashboard")}>
              Voltar ao painel
            </button>
          ) : null}
        </div>
      </div>

      {pageError ? <div className="partial-banner"><CloudOff size={17} /> {pageError}</div> : null}
      {actionMessage ? <div className="success-message">{actionMessage}</div> : null}
      {actionError ? <div className="form-error">{actionError}</div> : null}

      <div className="motostock-grid four-columns">
        <article className="panel">
          <div className="panel-header"><div><h3>Status da API</h3><span>FastAPI local</span></div><Wifi size={20} /></div>
          <Availability available={apiAvailable} label="FastAPI" detail={connection?.api_error || undefined} />
          <Availability available={modelAvailable} label="Modelo XGBoost" detail={modelAvailable ? "Carregado" : "Indisponível"} />
          <button className="ghost-button small" type="button" disabled={busyAction === "connection"} onClick={() => void handleCheckConnection()}>
            <RefreshCw size={14} /> Testar conexão
          </button>
        </article>
        <article className="panel">
          <div className="panel-header"><div><h3>Assistente</h3><span>Ollama e chat</span></div><Sparkles size={20} /></div>
          <Availability available={ollamaAvailable} label="Ollama" detail={connection?.assistant_error || undefined} />
          <Availability available={chatAvailable} label={connection?.assistant?.model || "Modelo de chat"} detail={chatAvailable ? "Pronto" : "Indisponível"} />
          <p className="hint">Se o Ollama estiver desligado, previsões e recomendações continuam disponíveis.</p>
        </article>
        <article className="panel">
          <div className="panel-header"><div><h3>Último sync</h3><span>Outbox local</span></div><Database size={20} /></div>
          <strong className="large-number">{syncStatus?.last_sync_at ? formatDateTime(syncStatus.last_sync_at) : "Ainda não"}</strong>
          <span className="hint">{syncStatus?.synced || 0} evento(s) confirmado(s)</span>
        </article>
        <article className="panel">
          <div className="panel-header"><div><h3>Pendências</h3><span>Não bloqueiam o caixa</span></div><ShieldAlert size={20} /></div>
          <div className="mini-counts">
            <span>Vendas <strong>{syncStatus?.pending_sales || 0}</strong></span>
            <span>Estoque <strong>{syncStatus?.pending_inventory_snapshots || 0}</strong></span>
            <span>Bloqueados <strong>{syncStatus?.blocked || 0}</strong></span>
            <span>Falhos <strong>{syncStatus?.failed || 0}</strong></span>
          </div>
        </article>
      </div>

      <article className="panel">
        <div className="panel-header">
          <div><h3>Sincronização offline-first</h3><span>Eventos permanecem no SQLite local até confirmação da API.</span></div>
          <div className="page-actions">
            <button className="ghost-button small" type="button" disabled={busyAction !== null} onClick={() => void handleBackfill()}>Preparar histórico</button>
            <button className="ghost-button small" type="button" disabled={busyAction !== null} onClick={() => void handleSync(false)}>Sincronizar agora</button>
            <button className="primary-button small" type="button" disabled={busyAction !== null || (syncStatus?.failed || 0) === 0} onClick={() => void handleSync(true)}>Tentar novamente</button>
          </div>
        </div>
        <div className="sync-detail-grid">
          <div><strong>{syncStatus?.pending_sales || 0}</strong><span>vendas pendentes</span></div>
          <div><strong>{syncStatus?.pending_inventory_snapshots || 0}</strong><span>snapshots pendentes</span></div>
          <div><strong>{syncStatus?.blocked || 0}</strong><span>eventos bloqueados</span></div>
          <div><strong>{syncStatus?.failed || 0}</strong><span>eventos falhos</span></div>
          <div className="wide-sync-detail"><strong>Último erro</strong><span>{syncStatus?.last_error || "Nenhum erro registrado."}</span></div>
        </div>
      </article>

      <article className="panel">
        <div className="panel-header">
          <div><h3>Mapeamento de produtos</h3><span>O catálogo vem exclusivamente de GET /products; sem mapping, o POS continua funcionando localmente.</span></div>
          <Settings2 size={21} />
        </div>
        {catalog ? (
          <div className="mapping-table-wrap">
            <table className="data-table mapping-table">
              <thead><tr><th>Produto local</th><th>SKU</th><th>Categoria</th><th>Produto MotoStock</th><th>Lead time</th><th>Status</th></tr></thead>
              <tbody>
                {localProducts.map((product) => {
                  const mapping = mappingByProductId.get(product.id);
                  const selectedName = mapping?.motostock_product_name || "";
                  return (
                    <tr key={product.id}>
                      <td><strong>{product.name}</strong></td>
                      <td>{product.sku}</td>
                      <td>{product.category}</td>
                      <td>
                        <select
                          aria-label={`Mapping de ${product.name}`}
                          value={selectedName}
                          disabled={busyAction === `mapping-${product.id}`}
                          onChange={(event) => void handleMappingChange(product.id, event.target.value)}
                        >
                          <option value="">Não mapeado</option>
                          {catalog.products.map((catalogProduct) => <option key={catalogProduct} value={catalogProduct}>{catalogProduct}</option>)}
                        </select>
                      </td>
                      <td>
                        <input
                          className="compact-number"
                          type="number"
                          min="1"
                          max="365"
                          value={leadTimes[product.id] ?? String(mapping?.supplier_lead_time_days ?? 7)}
                          onChange={(event) => setLeadTimes((current) => ({ ...current, [product.id]: event.target.value }))}
                        /> dias
                      </td>
                      <td><span className={`badge ${mapping ? "success" : "muted"}`}>{mapping ? "Mapeado" : "Não mapeado"}</span></td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        ) : (
          <div className="state-box"><CloudOff size={22} /><strong>Catálogo MotoStock indisponível</strong><span>Conecte a FastAPI para editar mappings. O caixa local não é afetado.</span></div>
        )}
        <p className="hint">Cold start: produtos novos ou não mapeados não são enviados ao modelo até uma confirmação explícita.</p>
        {unmappedProducts.length > 0 ? <div className="partial-banner"><AlertTriangle size={16} /> {unmappedProducts.length} produto(s) local(is) ainda não mapeado(s).</div> : null}
      </article>

      <div className="motostock-grid two-columns">
        <article className="panel">
          <div className="panel-header">
            <div><h3>Recomendações</h3><span>Leitura consultiva; não altera estoque.</span></div>
            <div className="page-actions">
              <select value={recommendationHorizon} onChange={(event) => setRecommendationHorizon(Number(event.target.value))} aria-label="Horizonte das recomendações">
                {[7, 14, 30].map((days) => <option key={days} value={days}>{days} dias</option>)}
              </select>
              <button className="primary-button small" type="button" disabled={busyAction !== null} onClick={() => void handleRefreshRecommendations()}><RefreshCw size={14} /> Atualizar análise</button>
            </div>
          </div>
          {summary ? (
            <div className="summary-cards">
              <div><strong>{summary.critical_products}</strong><span>Críticos</span></div>
              <div><strong>{summary.warning_products}</strong><span>Atenção</span></div>
              <div><strong>{summary.healthy_products}</strong><span>Saudáveis</span></div>
              <div><strong>{summary.overstock_products}</strong><span>Excesso</span></div>
              <div><strong>{summary.total_recommended_purchase_units}</strong><span>Unidades para compra</span></div>
            </div>
          ) : null}
          {!recommendations ? (
            <EmptyState title="Nenhuma recomendação persistida" description="Sincronize pendências e atualize a análise para gerar o primeiro resultado." />
          ) : (
            <div className="table-scroll">
              <table className="data-table">
                <thead><tr><th>Produto</th><th>Demanda</th><th>Estoque</th><th>Necessário</th><th>Compra</th><th>Lead</th><th>Status</th><th>Prioridade</th></tr></thead>
                <tbody>{recommendations.recommendations.map((item) => <tr key={item.product_name}>
                  <td><strong>{item.product_name}</strong></td>
                  <td>{item.forecasted_demand_units}</td>
                  <td>{item.current_stock}</td>
                  <td>{item.required_stock}</td>
                  <td>{item.recommended_purchase_quantity}</td>
                  <td>{item.supplier_lead_time_days}d</td>
                  <td><StatusBadge status={item.stock_status} /></td>
                  <td>{item.priority_score}</td>
                </tr>)}</tbody>
              </table>
            </div>
          )}
          {recommendations ? <p className="hint">Gerado em {formatDateTime(recommendations.generated_at)} · modelo {recommendations.selected_model} · horizonte {recommendations.horizon_days} dias</p> : null}
        </article>

        <article className="panel">
          <div className="panel-header"><div><h3>Previsão por produto</h3><span>Somente produtos mapeados · previsão não é garantia.</span></div><Sparkles size={20} /></div>
          {mappedProducts.length === 0 ? <EmptyState title="Nenhum produto mapeado" description="Confirme um mapping para habilitar o forecast." /> : <>
            <div className="form-grid compact-form">
              <label>Produto
                <select value={forecastProductId ?? ""} onChange={(event) => setForecastProductId(event.target.value ? Number(event.target.value) : null)}>
                  <option value="">Selecione</option>
                  {mappedProducts.map((product) => <option key={product.id} value={product.id}>{product.name}</option>)}
                </select>
              </label>
              <label>Horizonte: {forecastHorizon} dias
                <input type="range" min="1" max="30" value={forecastHorizon} onChange={(event) => setForecastHorizon(Number(event.target.value))} />
              </label>
            </div>
            <button className="ghost-button" type="button" disabled={forecastLoading || forecastProductId === null} onClick={() => void handleForecast()}>{forecastLoading ? "Calculando..." : "Gerar previsão"}</button>
            {prediction ? <>
              <div className="forecast-total"><span>Total previsto</span><strong>{prediction.forecasted_demand_units} un.</strong><small>{prediction.forecast_start_date} até {prediction.forecast_end_date}</small></div>
              <div className="chart-wrap compact-chart"><ResponsiveContainer width="100%" height={250}><LineChart data={prediction.daily_forecast}><CartesianGrid strokeDasharray="3 3" stroke="#2d3037" /><XAxis dataKey="date" tick={{ fill: "#c7cad1", fontSize: 10 }} /><YAxis tick={{ fill: "#c7cad1", fontSize: 10 }} /><Tooltip contentStyle={{ background: "#14161b", border: "1px solid #343841", color: "#f4f4f5" }} /><Line type="monotone" dataKey="forecast_non_negative" name="Previsão" stroke="#f5b83d" strokeWidth={3} dot={false} /></LineChart></ResponsiveContainer></div>
            </> : null}
          </>}
        </article>
      </div>

      <div className="motostock-grid two-columns">
        <article className="panel">
          <div className="panel-header"><div><h3>Assistente MotoStock</h3><span>Sem prompts internos ou chain of thought.</span></div><BrainCircuit size={21} /></div>
          <div className="assistant-examples">
            {["Quais produtos estão críticos?", "Quanto devo comprar de Bag Delivery 45L?", "Por que esse produto foi classificado como crítico?", "Qual é a previsão para os próximos 14 dias?"].map((example) => <button key={example} type="button" className="ghost-button small" onClick={() => void handleAssistant(example)}>{example}</button>)}
          </div>
          <div className="assistant-input"><textarea value={assistantMessage} onChange={(event) => setAssistantMessage(event.target.value)} placeholder="Pergunte sobre estoque, previsão ou limitações do modelo..." /><button className="primary-button" type="button" disabled={assistantLoading || !assistantMessage.trim()} onClick={() => void handleAssistant()}><Send size={16} /> {assistantLoading ? "Enviando..." : "Enviar"}</button></div>
          {!chatAvailable && connection ? <div className="partial-banner"><CloudOff size={16} /> Chat indisponível; previsões e recomendações continuam funcionando.</div> : null}
          {assistantResponse ? <div className="assistant-response"><strong>{assistantResponse.model}</strong><p>{assistantResponse.answer}</p>{assistantResponse.tools_used.length > 0 ? <div className="hint">Tools utilizadas: {assistantResponse.tools_used.join(", ")}</div> : null}{assistantResponse.sources.length > 0 ? <div className="source-list"><strong>Fontes RAG</strong>{assistantResponse.sources.map((source) => <span key={`${source.source}-${source.chunk_id}`}>{source.source} · {source.section} · score {source.score.toFixed(3)}</span>)}</div> : null}</div> : null}
        </article>

        <article className="panel">
          <div className="panel-header"><div><h3>Configuração local</h3><span>Somente endereço e timeout; sem credenciais.</span></div><Settings2 size={21} /></div>
          {settings ? <div className="form-grid compact-form">
            <label>URL base da API
              <input value={settings.api_base_url} onChange={(event) => setSettings({ ...settings, api_base_url: event.target.value })} placeholder="http://127.0.0.1:8000" />
            </label>
            <label>Timeout (segundos)
              <input type="number" min="1" max="120" value={settings.api_timeout_seconds} onChange={(event) => setSettings({ ...settings, api_timeout_seconds: Number(event.target.value) })} />
            </label>
            <button className="ghost-button" type="button" disabled={busyAction === "settings"} onClick={() => void handleSaveSettings()}>Salvar configuração</button>
          </div> : <ErrorState title="Configuração indisponível" description="A configuração local não pôde ser carregada." />}
          <p className="hint">Defaults: MOTOSTOCK_API_BASE_URL=http://127.0.0.1:8000 e MOTOSTOCK_API_TIMEOUT_SECONDS=15.</p>
        </article>
      </div>
    </section>
  );
}
