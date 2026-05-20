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
    models/
    repositories/
```

A UI chama comandos Tauri por `invoke`. Os comandos delegam para repositórios Rust, que concentram validações, transações e acesso ao SQLite local.

## Banco de dados local

Na primeira execução, o app cria automaticamente o banco `loja_motoboy_sd.sqlite` na pasta de dados da aplicação. As migrations criam:

- `products`
- `sales`
- `sale_items`
- `stock_movements`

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

## Screenshots

Adicione capturas após rodar o app:

- `docs/screenshots/dashboard.png`
- `docs/screenshots/pos.png`
- `docs/screenshots/products.png`
- `docs/screenshots/stock.png`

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
