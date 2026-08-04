import fs from "node:fs/promises";
import fsSync from "node:fs";
import path from "node:path";
import { spawn, spawnSync } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const outputDir = path.join(rootDir, "docs", "screenshots");
const appUrl = "http://127.0.0.1:1420";
const chromePath = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe";

const demoProducts = [
  {
    id: 1,
    name: "Capacete Pro Tork Evolution",
    sku: "CAP-PT-EVO",
    category: "Capacetes",
    description: "Capacete fechado com viseira cristal.",
    cost_price: 128.9,
    sale_price: 219.9,
    stock_quantity: 8,
    minimum_stock: 6,
    active: true
  },
  {
    id: 2,
    name: "Bag Delivery 45L",
    sku: "BAG-DEL-45",
    category: "Bags de Entrega",
    description: "Bag térmica reforçada para entregas.",
    cost_price: 94,
    sale_price: 169.9,
    stock_quantity: 12,
    minimum_stock: 5,
    active: true
  },
  {
    id: 3,
    name: "Suporte de Celular Reforçado",
    sku: "SUP-CEL-REF",
    category: "Suportes",
    description: "Suporte articulado com trava de segurança.",
    cost_price: 22.5,
    sale_price: 49.9,
    stock_quantity: 18,
    minimum_stock: 5,
    active: true
  },
  {
    id: 4,
    name: "Capa de Chuva Motoboy PVC",
    sku: "CAPA-PVC-MB",
    category: "Capas de Chuva",
    description: "Capa de chuva resistente para jornada de entregas.",
    cost_price: 41,
    sale_price: 79.9,
    stock_quantity: 4,
    minimum_stock: 6,
    active: true
  },
  {
    id: 5,
    name: "Luva Antiderrapante",
    sku: "LUVA-ANTD",
    category: "Luvas",
    description: "Luva com grip para pilotagem.",
    cost_price: 17.8,
    sale_price: 39.9,
    stock_quantity: 7,
    minimum_stock: 8,
    active: true
  },
  {
    id: 6,
    name: "Elástico Aranha para Moto",
    sku: "ELAS-ARN-6",
    category: "Acessórios",
    description: "Elástico com seis pontas para cargas.",
    cost_price: 9.4,
    sale_price: 24.9,
    stock_quantity: 30,
    minimum_stock: 8,
    active: true
  },
  {
    id: 7,
    name: "Baú/Bauleto 45L",
    sku: "BAU-45L-PTO",
    category: "Acessórios",
    description: "Bauleto preto com base de fixação.",
    cost_price: 154,
    sale_price: 289.9,
    stock_quantity: 4,
    minimum_stock: 2,
    active: true
  },
  {
    id: 8,
    name: "Jaqueta Impermeável",
    sku: "JAQ-IMP-MB",
    category: "Segurança",
    description: "Jaqueta com faixas refletivas.",
    cost_price: 76,
    sale_price: 149.9,
    stock_quantity: 6,
    minimum_stock: 3,
    active: true
  }
].map((product) => ({
  ...product,
  created_at: "2026-07-01T09:00:00-03:00",
  updated_at: "2026-08-04T13:40:00-03:00"
}));

const stockMovements = [
  {
    id: 101,
    product_id: 2,
    product_name: "Bag Delivery 45L",
    sku: "BAG-DEL-45",
    movement_type: "SALE",
    quantity: 2,
    previous_quantity: 14,
    new_quantity: 12,
    reason: "Venda #00482",
    created_at: "2026-08-04T13:37:00-03:00"
  },
  {
    id: 102,
    product_id: 4,
    product_name: "Capa de Chuva Motoboy PVC",
    sku: "CAPA-PVC-MB",
    movement_type: "SALE",
    quantity: 1,
    previous_quantity: 5,
    new_quantity: 4,
    reason: "Venda #00481",
    created_at: "2026-08-04T13:15:00-03:00"
  },
  {
    id: 103,
    product_id: 3,
    product_name: "Suporte de Celular Reforçado",
    sku: "SUP-CEL-REF",
    movement_type: "IN",
    quantity: 12,
    previous_quantity: 6,
    new_quantity: 18,
    reason: "Reposição de fornecedor",
    created_at: "2026-08-04T11:50:00-03:00"
  },
  {
    id: 104,
    product_id: 5,
    product_name: "Luva Antiderrapante",
    sku: "LUVA-ANTD",
    movement_type: "SALE",
    quantity: 3,
    previous_quantity: 10,
    new_quantity: 7,
    reason: "Venda #00480",
    created_at: "2026-08-04T10:44:00-03:00"
  },
  {
    id: 105,
    product_id: 7,
    product_name: "Baú/Bauleto 45L",
    sku: "BAU-45L-PTO",
    movement_type: "ADJUSTMENT",
    quantity: 1,
    previous_quantity: 3,
    new_quantity: 4,
    reason: "Conferência de inventário",
    created_at: "2026-08-04T09:22:00-03:00"
  }
];

const dashboardMetrics = {
  today_sales_count: 18,
  today_revenue: 4287.5,
  product_count: demoProducts.length,
  low_stock_count: 3,
  top_products: [
    { product_id: 2, name: "Bag Delivery 45L", quantity_sold: 36, revenue: 6116.4 },
    { product_id: 3, name: "Suporte de Celular", quantity_sold: 29, revenue: 1447.1 },
    { product_id: 5, name: "Luva Antiderrapante", quantity_sold: 24, revenue: 957.6 },
    { product_id: 1, name: "Capacete Pro Tork", quantity_sold: 17, revenue: 3738.3 },
    { product_id: 4, name: "Capa de Chuva", quantity_sold: 15, revenue: 1198.5 }
  ],
  recent_sales: [
    { id: 482, sale_number: "#00482", subtotal: 349.8, discount: 0, total: 349.8, payment_method: "PIX", created_at: "2026-08-04T13:37:00-03:00" },
    { id: 481, sale_number: "#00481", subtotal: 389.7, discount: 20, total: 369.7, payment_method: "CREDIT_CARD", created_at: "2026-08-04T13:15:00-03:00" },
    { id: 480, sale_number: "#00480", subtotal: 319.2, discount: 0, total: 319.2, payment_method: "DEBIT_CARD", created_at: "2026-08-04T10:44:00-03:00" },
    { id: 479, sale_number: "#00479", subtotal: 219.9, discount: 0, total: 219.9, payment_method: "PIX", created_at: "2026-08-04T09:58:00-03:00" },
    { id: 478, sale_number: "#00478", subtotal: 489.8, discount: 30, total: 459.8, payment_method: "CASH", created_at: "2026-08-03T18:26:00-03:00" }
  ],
  low_stock_products: demoProducts.filter((product) => [1, 4, 5].includes(product.id))
};

const mappings = demoProducts.map((product, index) => ({
  local_product_id: product.id,
  local_product_name: product.name,
  local_sku: product.sku,
  category: product.category,
  motostock_product_name: product.name,
  supplier_lead_time_days: [10, 5, 4, 3, 7, 2, 12, 6][index],
  created_at: "2026-07-01T09:00:00-03:00",
  updated_at: "2026-08-04T13:40:00-03:00"
}));

const recommendations = [
  { product_name: "Bag Delivery 45L", forecast_horizon_days: 14, forecasted_demand_raw: 47.6, forecasted_demand_non_negative: 47.6, forecasted_demand_units: 48, current_stock: 12, safety_stock: 10, required_stock: 58, recommended_purchase_quantity: 46, supplier_lead_time_days: 5, stock_status: "critical", priority_score: 92.4 },
  { product_name: "Capa de Chuva Motoboy PVC", forecast_horizon_days: 14, forecasted_demand_raw: 37.5, forecasted_demand_non_negative: 37.5, forecasted_demand_units: 38, current_stock: 4, safety_stock: 8, required_stock: 46, recommended_purchase_quantity: 42, supplier_lead_time_days: 3, stock_status: "critical", priority_score: 86.7 },
  { product_name: "Luva Antiderrapante", forecast_horizon_days: 14, forecasted_demand_raw: 30.6, forecasted_demand_non_negative: 30.6, forecasted_demand_units: 31, current_stock: 7, safety_stock: 6, required_stock: 37, recommended_purchase_quantity: 30, supplier_lead_time_days: 7, stock_status: "warning", priority_score: 71.2 },
  { product_name: "Capacete Pro Tork Evolution", forecast_horizon_days: 14, forecasted_demand_raw: 28.3, forecasted_demand_non_negative: 28.3, forecasted_demand_units: 29, current_stock: 8, safety_stock: 5, required_stock: 34, recommended_purchase_quantity: 26, supplier_lead_time_days: 10, stock_status: "warning", priority_score: 60.8 },
  { product_name: "Suporte de Celular Reforçado", forecast_horizon_days: 14, forecasted_demand_raw: 23.5, forecasted_demand_non_negative: 23.5, forecasted_demand_units: 24, current_stock: 18, safety_stock: 9, required_stock: 33, recommended_purchase_quantity: 15, supplier_lead_time_days: 4, stock_status: "warning", priority_score: 55.3 },
  { product_name: "Elástico Aranha para Moto", forecast_horizon_days: 14, forecasted_demand_raw: 13.2, forecasted_demand_non_negative: 13.2, forecasted_demand_units: 14, current_stock: 30, safety_stock: 5, required_stock: 19, recommended_purchase_quantity: 0, supplier_lead_time_days: 2, stock_status: "overstock", priority_score: 8.4 }
];

const recommendationSummary = {
  selected_model: "XGBoost",
  forecast_horizon_days: 14,
  total_products: 8,
  critical_products: 2,
  warning_products: 3,
  healthy_products: 1,
  overstock_products: 2,
  total_recommended_purchase_units: 159,
  highest_priority_product: "Bag Delivery 45L"
};

const dailyForecast = [3, 4, 2, 3, 4, 3, 4, 3, 4, 3, 3, 4, 3, 5].map((value, index) => ({
  date: `${String(index + 5).padStart(2, "0")}/08`,
  forecast_raw: value,
  forecast_non_negative: value
}));

const prediction = {
  product_name: "Bag Delivery 45L",
  forecast_start_date: "05/08/2026",
  forecast_end_date: "18/08/2026",
  horizon_days: 14,
  forecasted_demand_raw: 47.6,
  forecasted_demand_units: 48,
  daily_forecast: dailyForecast
};

const assistantResponse = {
  answer: "Para Bag Delivery 45L, a compra recomendada para os próximos 14 dias é de 46 unidades.\n\n- Estoque atual: 12 unidades\n- Demanda prevista: 48 unidades\n- Estoque de segurança: 10 unidades\n- Estoque necessário: 58 unidades\n- Prazo do fornecedor: 5 dias\n- Prioridade: 92,4\n- Status: crítico",
  model: "qwen3:4b",
  tools_used: [],
  sources: [
    { source: "stock_recommendation_rules.md", section: "Priority Score", chunk_id: "priority-001", score: 0.92 },
    { source: "system_architecture.md", section: "Assistant tools", chunk_id: "tools-001", score: 0.87 }
  ]
};

const mockInvokeScript = String.raw`
  (() => {
    const mode = new URLSearchParams(window.location.search).get("mode") || "online";
    const offline = mode === "offline";
    const products = ${JSON.stringify(demoProducts)};
    const movements = ${JSON.stringify(stockMovements)};
    const dashboard = ${JSON.stringify(dashboardMetrics)};
    const mappings = ${JSON.stringify(mappings)};
    const recommendations = ${JSON.stringify(recommendations)};
    const summary = ${JSON.stringify(recommendationSummary)};
    const prediction = ${JSON.stringify(prediction)};
    const assistant = ${JSON.stringify(assistantResponse)};
    const sync = offline
      ? { pending_sales: 3, pending_inventory_snapshots: 2, blocked: 1, failed: 0, synced: 8, last_sync_at: "2026-08-04T12:58:00-03:00", last_error: null }
      : { pending_sales: 2, pending_inventory_snapshots: 3, blocked: 0, failed: 0, synced: 12, last_sync_at: "2026-08-04T13:42:00-03:00", last_error: null };

    window.__TAURI_INTERNALS__ = {
      invoke: async (command, args = {}) => {
        if (command === "list_products" || command === "list_stock") return products;
        if (command === "search_sale_products") {
          const search = String(args.search || "").trim().toLowerCase();
          return search ? products.filter((product) => [product.name, product.sku, product.category].some((value) => value.toLowerCase().includes(search))) : products;
        }
        if (command === "get_dashboard_metrics") return dashboard;
        if (command === "list_stock_movements") return movements;
        if (command === "get_motostock_settings") return { api_base_url: "http://127.0.0.1:8000", api_timeout_seconds: 15 };
        if (command === "check_motostock_connection") {
          return offline
            ? { api: null, assistant: null, api_error: "A API está indisponível no momento.", assistant_error: "O assistente aguarda a reconexão com o serviço." }
            : { api: { status: "ok", project: "MotoStock AI", model_loaded: true }, assistant: { status: "ok", ollama_available: true, model: "qwen3:4b", model_available: true }, api_error: null, assistant_error: null };
        }
        if (command === "get_motostock_catalog") {
          if (offline) throw new Error("FastAPI indisponível; catálogo será atualizado após a reconexão.");
          return { count: products.length, products: products.map((product) => product.name) };
        }
        if (command === "get_motostock_product_mappings") return offline ? mappings.slice(0, 4) : mappings;
        if (command === "get_motostock_unmapped_products") return offline ? products.slice(4, 5) : [];
        if (command === "get_motostock_sync_status") return sync;
        if (command === "get_motostock_recommendations") return offline ? null : { generated_at: "2026-08-04T13:44:00-03:00", selected_model: "XGBoost", horizon_days: 14, count: recommendations.length, recommendations };
        if (command === "get_motostock_recommendation_summary") {
          if (offline) throw new Error("Recomendações aguardando a disponibilidade da API.");
          return summary;
        }
        if (command === "predict_motostock_demand") return prediction;
        if (command === "ask_motostock_assistant") return assistant;
        if (command === "get_motostock_product_mappings") return mappings;
        return null;
      }
    };
  })();
`;

async function waitForApp() {
  for (let attempt = 0; attempt < 60; attempt += 1) {
    try {
      const response = await fetch(`${appUrl}/`);
      if (response.ok) return;
    } catch {
      // The dev server may still be starting.
    }
    await wait(250);
  }
  throw new Error(`Vite não respondeu em ${appUrl}`);
}

async function ensureDevServer() {
  try {
    await waitForApp();
    return null;
  } catch {
    const child = spawn(
      process.platform === "win32" ? "cmd.exe" : "npm",
      process.platform === "win32"
        ? ["/d", "/s", "/c", "npm run dev -- --host 127.0.0.1"]
        : ["run", "dev", "--", "--host", "127.0.0.1"],
      {
      cwd: rootDir,
      stdio: "ignore",
      windowsHide: true,
      detached: true
      }
    );
    child.unref();
    await waitForApp();
    return child;
  }
}

async function waitForText(page, text) {
  await page.getByText(text, { exact: false }).first().waitFor({ state: "visible", timeout: 15000 });
}

async function openView(page, label, heading) {
  await page.goto(`${appUrl}/?mode=online`, { waitUntil: "domcontentloaded" });
  await page.getByRole("button", { name: label, exact: true }).click();
  await page.getByRole("heading", { name: heading, exact: true }).waitFor({ state: "visible", timeout: 15000 });
  await page.evaluate(() => document.activeElement?.blur());
}

async function applyScreenshotBranding(page) {
  await page.evaluate(() => {
    const logoSvg = `<svg xmlns="http://www.w3.org/2000/svg" width="420" height="90" viewBox="0 0 420 90"><rect width="420" height="90" rx="14" fill="#151820"/><circle cx="42" cy="45" r="23" fill="#f5b83d"/><path d="M30 52h24M34 42h16" stroke="#151006" stroke-width="6" stroke-linecap="round"/><text x="82" y="55" fill="#f4f4f5" font-family="Arial, sans-serif" font-size="30" font-weight="700">MotoBoy POS</text></svg>`;
    const dataUrl = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(logoSvg)}`;
    document.querySelectorAll("img").forEach((image) => {
      image.src = dataUrl;
      image.alt = "MotoBoy POS";
    });
    const title = document.querySelector(".topbar-brand h1");
    if (title) title.textContent = "MotoBoy POS";
    document.querySelectorAll("article.panel").forEach((panel) => {
      if (panel.textContent?.includes("Configuração local")) {
        panel.remove();
      }
    });
  });
}

async function scrollToHeading(page, headingText) {
  await page.evaluate((text) => {
    const heading = [...document.querySelectorAll("h3")].find((element) => element.textContent?.includes(text));
    if (!heading) throw new Error(`Seção não encontrada: ${text}`);
    const top = heading.getBoundingClientRect().top + window.scrollY - 18;
    window.scrollTo(0, Math.max(0, top));
  }, headingText);
  await wait(200);
  await page.evaluate(() => document.activeElement?.blur());
}

async function capturePage(page, fileName) {
  await applyScreenshotBranding(page);
  await page.screenshot({ path: path.join(outputDir, fileName), animations: "disabled" });
}

async function captureDashboard(page) {
  await page.goto(`${appUrl}/?mode=online`, { waitUntil: "domcontentloaded" });
  await waitForText(page, "Painel da loja");
  await page.addStyleTag({
    content: `
      .page { gap: 12px !important; }
      .dashboard-brand-strip { display: none !important; }
      .dashboard-brand-strip { min-height: 62px !important; padding: 10px 14px !important; }
      .dashboard-brand-strip img { max-height: 40px !important; }
      .page-title-row { min-height: 42px !important; }
      .metric-card { min-height: 100px !important; padding: 12px !important; }
      .integration-dashboard-card { padding: 12px !important; gap: 8px !important; }
      .dashboard-grid { gap: 10px !important; }
      .dashboard-grid > .panel { padding: 12px !important; }
      .dashboard-grid .chart-wrap { min-height: 112px !important; margin-top: 8px !important; }
      .dashboard-grid .chart-wrap > div { height: 112px !important; }
      .dashboard-grid .compact-list { gap: 6px !important; margin-top: 8px !important; }
      .dashboard-grid .compact-list button { min-height: 46px !important; padding: 8px !important; }
      .dashboard-grid .data-table th, .dashboard-grid .data-table td { padding: 7px !important; }
    `
  });
  await page.waitForFunction(() => document.querySelectorAll(".recharts-bar-rectangle").length >= 5, null, { timeout: 15000 });
  await page.evaluate(() => window.scrollTo(0, 32));
  await capturePage(page, "pos-dashboard.png");
}

async function captureSale(page) {
  await openView(page, "Caixa", "Caixa");
  await page.locator(".product-tile").nth(1).waitFor({ state: "visible" });
  await page.locator(".product-tile").nth(1).click();
  await page.locator(".product-tile").nth(0).click();
  await page.getByRole("button", { name: /Cartao de Credito|Cartão de Crédito/ }).click();
  await waitForText(page, "2 item(ns) na venda atual");
  await capturePage(page, "pos-sale.png");
}

async function captureStock(page) {
  await openView(page, "Estoque", "Estoque");
  await waitForText(page, "Estoque atual");
  await capturePage(page, "pos-stock.png");
}

async function openMotoStock(page, mode = "online") {
  await page.goto(`${appUrl}/?mode=${mode}`, { waitUntil: "domcontentloaded" });
  await page.getByRole("button", { name: "MotoStock AI", exact: true }).click();
  await page.getByRole("heading", { name: "MotoStock AI", exact: true }).waitFor({ state: "visible", timeout: 15000 });
  await waitForText(page, "Status da API");
  await page.evaluate(() => document.activeElement?.blur());
}

async function captureMotoStock(page) {
  await openMotoStock(page);
  await capturePage(page, "motostock-integration.png");

  await scrollToHeading(page, "Recomendações");
  await capturePage(page, "motostock-recommendations.png");

  const forecastPanel = page.locator("article.panel").filter({ has: page.getByRole("heading", { name: "Previsão por produto", exact: true }) });
  await forecastPanel.locator("select").selectOption({ label: "Bag Delivery 45L" });
  await forecastPanel.getByRole("button", { name: "Gerar previsão", exact: true }).click();
  await forecastPanel.getByText("Total previsto", { exact: true }).waitFor({ state: "visible", timeout: 15000 });
  await page.waitForFunction(() => {
    const curve = document.querySelector(".recharts-line-curve");
    return Boolean(curve && typeof curve.getTotalLength === "function" && curve.getTotalLength() > 200);
  }, null, { timeout: 15000 });
  await scrollToHeading(page, "Previsão por produto");
  await capturePage(page, "motostock-forecast.png");

  const assistantButton = page.getByRole("button", { name: /Quanto devo comprar de Bag Delivery 45L/ });
  await assistantButton.click();
  await page.locator(".assistant-response").waitFor({ state: "visible", timeout: 15000 });
  await scrollToHeading(page, "Assistente MotoStock");
  await capturePage(page, "motostock-assistant.png");
}

async function captureOffline(page) {
  await openMotoStock(page, "offline");
  await waitForText(page, "A integração está parcialmente disponível");
  await capturePage(page, "motostock-offline.png");
}

async function main() {
  await fs.mkdir(outputDir, { recursive: true });
  const server = await ensureDevServer();
  const browser = await chromium.launch({
    headless: true,
    executablePath: fsSync.existsSync(chromePath) ? chromePath : undefined,
    args: ["--disable-gpu", "--hide-scrollbars"]
  });
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  await page.addInitScript({ content: mockInvokeScript });

  try {
    await captureDashboard(page);
    await captureSale(page);
    await captureStock(page);
    await captureMotoStock(page);
    await captureOffline(page);
  } finally {
    await context.close();
    await browser.close();
    if (server?.pid) {
      try {
        if (process.platform === "win32") {
          spawnSync("taskkill", ["/pid", String(server.pid), "/t", "/f"], { stdio: "ignore", windowsHide: true });
        } else {
          process.kill(server.pid);
        }
      } catch {
        // The server may already have exited or been reused by another process.
      }
    }
  }

  const files = await fs.readdir(outputDir);
  console.log(`Generated ${files.filter((file) => file.endsWith(".png")).length} screenshots in ${outputDir}`);
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
