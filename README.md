# Loja do Motoboy SD - Caixa e Estoque

![Logo da Loja do Motoboy SD](src/assets/brand/caixa-motoboy-logo.png)

Aplicativo desktop instalavel de caixa e controle de estoque para uma loja de utensilios de motoboys e entregadores. O sistema funciona offline, salva os dados localmente em SQLite e foi estruturado como um MVP profissional para operacao de balcão.

## Problema resolvido

Lojas pequenas de acessórios para moto precisam vender rápido, controlar saldo real de estoque e acompanhar produtos críticos sem depender de internet ou de um backend remoto. Este app concentra cadastro de produtos, venda no caixa, baixa automática de estoque, ajustes manuais e painel local em uma aplicação desktop.

## Funcionalidades

- Cadastro, edição e desativação de produtos.
- Busca por nome, SKU/código ou categoria.
- Caixa rápido com carrinho, desconto, formas de pagamento e validação de estoque.
- Baixa automática de estoque ao finalizar venda.
- Histórico de movimentações de estoque.
- Ajuste manual de estoque com motivo.
- Painel com vendas do dia, faturamento, produtos ativos, estoque baixo, ranking de mais vendidos e vendas recentes.
- Seed inicial com produtos realistas da Loja do Motoboy SD.

## Stack

- Tauri
- React
- TypeScript
- Rust
- SQLite via `rusqlite`
- Recharts
- Lucide React

## Arquitetura

```text
src/
  app/
  components/
  features/
    dashboard/
    motostock/
    products/
    sales/
    stock/
  hooks/
  lib/
  types/
  utils/

src-tauri/
  src/
    commands/
    database/
    integrations/motostock/
    models/
    repositories/
    services/
```

A UI chama comandos Tauri por `invoke`. Os comandos delegam para repositórios Rust, que concentram validações, transações e acesso ao SQLite local.

## Banco de dados local

Na primeira execução, o app cria automaticamente o banco `loja_motoboy_sd.sqlite` na pasta de dados da aplicação. As migrations criam:

- `products`
- `sales`
- `sale_items`
- `stock_movements`
- `motostock_settings`
- `motostock_product_mappings`
- `motostock_sync_outbox`

## Integração com MotoStock AI

O POS continua sendo offline-first. O SQLite local é a fonte de verdade para
produtos, vendas, itens vendidos, saldo e movimentações. O MotoStock AI recebe
uma cópia analítica por HTTP, mas nunca altera automaticamente o estoque, os
produtos ou os valores do caixa.

```mermaid
flowchart LR
    POS[Motoboy POS]
    DB[(SQLite local)]
    Outbox[Sync Outbox]
    API[MotoStock FastAPI]
    AI[(SQLite analítico)]
    ML[XGBoost]
    Rules[Recommendation Engine]
    LLM[Qwen3 + RAG]

    POS --> DB
    DB --> Outbox
    Outbox --> API
    API --> AI
    AI --> ML
    ML --> Rules
    API --> LLM
    Rules --> POS
    LLM --> POS
```

As setas de retorno representam apenas leitura de recomendações, previsões e
respostas do assistant. Elas não representam escrita automática de estoque no
POS.

### Cliente e configuração

O React chama comandos Tauri por `invoke`. O cliente HTTP fica em Rust, usa
`reqwest` com JSON, timeout configurável, HTTP/HTTPS e mensagens de erro seguras.
O endereço e o timeout são persistidos localmente na tabela
`motostock_settings`; não há credenciais sensíveis.

Defaults:

```text
MOTOSTOCK_API_BASE_URL=http://127.0.0.1:8000
MOTOSTOCK_API_TIMEOUT_SECONDS=15
```

A tela MotoStock AI permite editar esses valores. Apenas URLs `http` e `https`
com host são aceitas, e o timeout fica entre 1 e 120 segundos.

### Mapeamento de produtos

O nome local não é a identidade do modelo. A tabela
`motostock_product_mappings` relaciona `local_product_id` ao nome exato
retornado por `GET /products` e guarda o lead time do fornecedor. O POS não
cria mappings por similaridade textual. Um produto sem mapping continua
vendável e aparece como “Não mapeado”; seus eventos ficam bloqueados até uma
confirmação explícita.

### Venda, estoque e outbox

Ao finalizar uma venda, uma única transação local grava a venda, os itens, a
baixa de estoque, as movimentações e um evento `sale_item` para cada item. O
evento usa `motoboy-pos:sale-item:{sale_item_id}` como `aggregate_key`,
`external_id` e `idempotency_key`. O preço e o total vêm dos snapshots gravados
no `sale_item`; o desconto é rateado proporcionalmente pelo subtotal.

Ajustes manuais gravam a movimentação e um evento `inventory_snapshot` na mesma
transação, usando `motoboy-pos:stock-movement:{stock_movement_id}`. Snapshots
atuais podem ser preparados separadamente após um backfill histórico.

`motostock_sync_outbox` é persistente, idempotente e mantém estados `pending`,
`blocked`, `failed` e `synced`. Falhas não removem eventos e não são ocultadas.
O comando de sync agrupa vendas em `POST /sales/batch` e estoque em
`POST /inventory/snapshots/batch`, marcando como `synced` somente depois de uma
resposta HTTP bem-sucedida. Não há polling agressivo nem loop infinito.

Para vendas históricas, use “Preparar histórico”. O backfill cria aggregate keys
estáveis, não duplica eventos, envia somente produtos mapeados e não inventa um
`current_stock_snapshot` histórico. Use “Sincronizar agora” depois que a API
estiver disponível e “Tentar novamente” para eventos falhos.

### Workspace MotoStock AI

A navegação contém a tela MotoStock AI com:

- status separado da FastAPI, XGBoost, Ollama e modelo de chat;
- eventos pendentes, bloqueados, falhos e último sync;
- tabela de mappings e produtos não mapeados;
- atualização de recomendações persistidas, com resumo e status `critical`,
  `warning`, `healthy` e `overstock`;
- forecast de 1 a 30 dias por produto mapeado, com gráfico diário;
- assistant com resposta, modelo, tools utilizadas e fontes RAG;
- estados de loading, vazio, parcial, stale, erro, retry e offline.

Se o Ollama estiver desligado, recomendações e previsões continuam utilizáveis;
somente o chat fica indisponível. A recomendação é consultiva e não cria ordem
de compra nem modifica o saldo local.

### Comandos Tauri principais

Os comandos de integração ficam em `src-tauri/src/commands/motostock_commands.rs`:

```text
get_motostock_settings / update_motostock_settings
check_motostock_connection / get_motostock_catalog
get_motostock_product_mappings / save_motostock_product_mapping
delete_motostock_product_mapping / get_motostock_unmapped_products
get_motostock_sync_status / sync_motostock_pending
retry_motostock_failed / backfill_motostock_history
queue_current_inventory_snapshots
get_motostock_recommendations / refresh_motostock_recommendations
get_motostock_recommendation_summary / predict_motostock_demand
ask_motostock_assistant
```

### Testes e limitações

Os testes Rust usam SQLite em memória e um mock HTTP local; não dependem da
FastAPI ou Ollama reais. Os testes React usam Vitest, React Testing Library e
jsdom. Execute:

```bash
npm run test:run
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
```

A integração local não possui autenticação, fila externa ou sincronização
automática em segundo plano. A API precisa estar acessível na rede local para o
sync, e o modelo precisa conhecer o produto para gerar previsões confiáveis.
Um smoke test visual do desktop exige iniciar `npm run tauri:dev` com FastAPI e
Ollama; testes automatizados não substituem essa verificação manual.

Também são inseridos produtos iniciais como capacete, bag de entrega, suporte de celular, capa de chuva, luva, elástico aranha, baú e jaqueta impermeável.

## Como rodar localmente

Pré-requisitos:

- Node.js
- Rust
- Dependências de sistema do Tauri para o seu sistema operacional

```bash
npm install
npm run tauri:dev
```

## Como gerar o instalador

```bash
npm run tauri:build
```

Os artefatos ficam em `src-tauri/target/release/bundle`.

## Screenshots de portfólio

As capturas usam dados demonstrativos controlados e substituem a marca local
por “MotoBoy POS” nas imagens. Para gerar novamente, execute:

```bash
npm run capture:screenshots
```

O comando inicia o Vite quando necessário, abre o frontend com Playwright,
navega pelas telas e salva as imagens em `docs/screenshots/`:

- `pos-dashboard.png`
- `pos-sale.png`
- `pos-stock.png`
- `motostock-integration.png`
- `motostock-recommendations.png`
- `motostock-forecast.png`
- `motostock-assistant.png`
- `motostock-offline.png`
- `motostock-architecture.svg`

## Estudo de caso para portfolio

**Contexto:** loja local com operação de balcão e catálogo voltado a motoboys.

**Decisão técnica:** Tauri foi escolhido para entregar uma experiência desktop real, com instalador, baixo consumo de recursos e acesso seguro a SQLite local.

**Resultado do MVP:** o operador consegue cadastrar produtos, vender com validação de saldo, manter histórico de estoque e acompanhar métricas do dia sem internet.

**Evoluções futuras:**

- Impressão de comprovante.
- Leitor de código de barras.
- Exportação CSV/PDF.
- Relatório por período.
- Cadastro de clientes.
- Backup local ou sincronização opcional.
