import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MotoStockPage } from "./MotoStockPage";
import { api } from "../../lib/api";
import type { Product } from "../../types/domain";

vi.mock("../../lib/api", () => ({
  api: {
    listProducts: vi.fn(),
    getMotoStockSettings: vi.fn(),
    checkMotoStockConnection: vi.fn(),
    getMotoStockCatalog: vi.fn(),
    getMotoStockProductMappings: vi.fn(),
    getMotoStockUnmappedProducts: vi.fn(),
    getMotoStockSyncStatus: vi.fn(),
    getMotoStockRecommendations: vi.fn(),
    getMotoStockRecommendationSummary: vi.fn(),
    updateMotoStockSettings: vi.fn(),
    deleteMotoStockProductMapping: vi.fn(),
    saveMotoStockProductMapping: vi.fn(),
    syncMotoStockPending: vi.fn(),
    retryMotoStockFailed: vi.fn(),
    backfillMotoStockHistory: vi.fn(),
    refreshMotoStockRecommendations: vi.fn(),
    predictMotoStockDemand: vi.fn(),
    askMotoStockAssistant: vi.fn()
  }
}));

const mockedApi = vi.mocked(api, { deep: true });

const products: Product[] = [
  {
    id: 1,
    name: "Bag Entregador 45L",
    sku: "BAG-DEL-45",
    category: "Bags de Entrega",
    description: "Bag",
    cost_price: 94,
    sale_price: 169.9,
    stock_quantity: 12,
    minimum_stock: 4,
    created_at: "2026-08-03T10:00:00Z",
    updated_at: "2026-08-03T10:00:00Z",
    active: true
  },
  {
    id: 2,
    name: "Bau/Bauleto 45L",
    sku: "BAU-45L-PTO",
    category: "Acessórios",
    description: "Bau",
    cost_price: 154,
    sale_price: 289.9,
    stock_quantity: 4,
    minimum_stock: 2,
    created_at: "2026-08-03T10:00:00Z",
    updated_at: "2026-08-03T10:00:00Z",
    active: true
  }
];

function configureWorkspace(overrides: { offline?: boolean; withRecommendation?: boolean } = {}) {
  const offline = overrides.offline === true;
  mockedApi.listProducts.mockResolvedValue(products);
  mockedApi.getMotoStockSettings.mockResolvedValue({
    api_base_url: "http://127.0.0.1:8000",
    api_timeout_seconds: 15
  });
  mockedApi.checkMotoStockConnection.mockResolvedValue(
    offline
      ? {
          api: null,
          assistant: null,
          api_error: "MotoStock API indisponível.",
          assistant_error: "Ollama indisponível."
        }
      : {
          api: { status: "ok", project: "MotoStock AI", model_loaded: true },
          assistant: {
            status: "ok",
            ollama_available: true,
            model: "qwen3:4b",
            model_available: true
          },
          api_error: null,
          assistant_error: null
        }
  );
  if (offline) {
    mockedApi.getMotoStockCatalog.mockRejectedValue(new Error("API offline"));
  } else {
    mockedApi.getMotoStockCatalog.mockResolvedValue({ count: 1, products: ["Bag Delivery 45L"] });
  }
  mockedApi.getMotoStockProductMappings.mockResolvedValue([]);
  mockedApi.getMotoStockUnmappedProducts.mockResolvedValue(products);
  mockedApi.getMotoStockSyncStatus.mockResolvedValue({
    pending_sales: 1,
    pending_inventory_snapshots: 1,
    blocked: 0,
    failed: 0,
    synced: 4,
    last_sync_at: null,
    last_error: null
  });
  mockedApi.getMotoStockRecommendations.mockResolvedValue(
    overrides.withRecommendation
      ? {
          generated_at: "2026-08-03T18:30:00Z",
          selected_model: "xgboost",
          horizon_days: 14,
          count: 1,
          recommendations: [
            {
              product_name: "Bag Delivery 45L",
              forecast_horizon_days: 14,
              forecasted_demand_raw: 11.2,
              forecasted_demand_non_negative: 11.2,
              forecasted_demand_units: 12,
              current_stock: 4,
              safety_stock: 3,
              required_stock: 15,
              recommended_purchase_quantity: 11,
              supplier_lead_time_days: 7,
              stock_status: "critical",
              priority_score: 92
            }
          ]
        }
      : null
  );
  mockedApi.getMotoStockRecommendationSummary.mockResolvedValue({
    selected_model: "xgboost",
    forecast_horizon_days: 14,
    total_products: 1,
    critical_products: overrides.withRecommendation ? 1 : 0,
    warning_products: 0,
    healthy_products: 0,
    overstock_products: 0,
    total_recommended_purchase_units: overrides.withRecommendation ? 11 : 0,
    highest_priority_product: overrides.withRecommendation ? "Bag Delivery 45L" : null
  });
  mockedApi.updateMotoStockSettings.mockResolvedValue({ api_base_url: "http://127.0.0.1:8000", api_timeout_seconds: 15 });
  mockedApi.deleteMotoStockProductMapping.mockResolvedValue(undefined);
  mockedApi.saveMotoStockProductMapping.mockResolvedValue({
    local_product_id: 1,
    local_product_name: "Bag Entregador 45L",
    local_sku: "BAG-DEL-45",
    category: "Bags de Entrega",
    motostock_product_name: "Bag Delivery 45L",
    supplier_lead_time_days: 7,
    created_at: "2026-08-03T18:30:00Z",
    updated_at: "2026-08-03T18:30:00Z"
  });
  mockedApi.syncMotoStockPending.mockResolvedValue({ attempted: 2, synced: 2, failed: 0, blocked: 0, errors: [] });
  mockedApi.retryMotoStockFailed.mockResolvedValue({ attempted: 1, synced: 1, failed: 0, blocked: 0, errors: [] });
  mockedApi.backfillMotoStockHistory.mockResolvedValue({ created: 2, blocked: 0, skipped: 0 });
  mockedApi.refreshMotoStockRecommendations.mockResolvedValue({
    status: "completed",
    run_key: "refresh:test",
    selected_model: "xgboost",
    horizon_days: 14,
    features_rows: 10,
    recommendations_count: 1,
    last_historical_date: "2026-08-03T00:00:00Z",
    started_at: "2026-08-03T18:30:00Z",
    finished_at: "2026-08-03T18:30:01Z"
  });
  mockedApi.predictMotoStockDemand.mockResolvedValue({
    product_name: "Bag Delivery 45L",
    forecast_start_date: "2026-08-04",
    forecast_end_date: "2026-08-17",
    horizon_days: 14,
    forecasted_demand_raw: 10.4,
    forecasted_demand_units: 11,
    daily_forecast: [{ date: "2026-08-04", forecast_raw: 0.7, forecast_non_negative: 0.7 }]
  });
  mockedApi.askMotoStockAssistant.mockResolvedValue({
    answer: "O produto está crítico por falta de cobertura.",
    model: "qwen3:4b",
    tools_used: ["get_recommendations"],
    sources: [{ source: "README.md", section: "Recommendation rules", chunk_id: "chunk-1", score: 0.8 }]
  });
}

describe("MotoStockPage", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    configureWorkspace();
  });

  it("keeps the workspace usable when the API is offline", async () => {
    configureWorkspace({ offline: true });

    render(<MotoStockPage />);

    expect(await screen.findByText("Catálogo MotoStock indisponível")).toBeInTheDocument();
    expect(screen.getByText(/dados locais continuam acessíveis/i)).toBeInTheDocument();
    expect(screen.getByText(/2 produto\(s\) local\(is\) ainda não mapeado/)).toBeInTheDocument();
  });

  it("shows recommendations, mapping controls, forecast and assistant provenance", async () => {
    configureWorkspace({ withRecommendation: true });
    mockedApi.getMotoStockProductMappings.mockResolvedValue([
      {
        local_product_id: 1,
        local_product_name: "Bag Entregador 45L",
        local_sku: "BAG-DEL-45",
        category: "Bags de Entrega",
        motostock_product_name: "Bag Delivery 45L",
        supplier_lead_time_days: 7,
        created_at: "2026-08-03T18:30:00Z",
        updated_at: "2026-08-03T18:30:00Z"
      }
    ]);
    mockedApi.getMotoStockUnmappedProducts.mockResolvedValue([products[1]]);

    render(<MotoStockPage />);

    expect(await screen.findByText("Crítico")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Mapping de Bau/Bauleto 45L"), { target: { value: "Bag Delivery 45L" } });
    await waitFor(() => expect(mockedApi.saveMotoStockProductMapping).toHaveBeenCalled());

    fireEvent.change(screen.getByLabelText("Produto"), { target: { value: "1" } });
    fireEvent.click(screen.getByRole("button", { name: "Gerar previsão" }));
    expect(await screen.findByText("Total previsto")).toBeInTheDocument();

    fireEvent.change(screen.getByPlaceholderText(/Pergunte sobre estoque/i), { target: { value: "Quais produtos estão críticos?" } });
    fireEvent.click(screen.getByRole("button", { name: /Enviar/ }));
    expect(await screen.findByText(/O produto está crítico/)).toBeInTheDocument();
    expect(screen.getByText(/Tools utilizadas/)).toBeInTheDocument();
    expect(screen.getByText(/Fontes RAG/)).toBeInTheDocument();
  });

  it("supports retry for failed outbox events", async () => {
    mockedApi.getMotoStockSyncStatus.mockResolvedValue({
      pending_sales: 0,
      pending_inventory_snapshots: 0,
      blocked: 0,
      failed: 1,
      synced: 0,
      last_sync_at: null,
      last_error: "API indisponível"
    });

    render(<MotoStockPage />);

    fireEvent.click(await screen.findByRole("button", { name: "Tentar novamente" }));
    await waitFor(() => expect(mockedApi.retryMotoStockFailed).toHaveBeenCalled());
  });
});
