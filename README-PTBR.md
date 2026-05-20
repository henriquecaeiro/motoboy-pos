# Motoboy POS

Aplicativo desktop de caixa e controle de estoque para uma loja de acessórios para motoboys.

[English version](README.md)

## Visão Geral

Motoboy POS é um app desktop feito para uma loja pequena que vende produtos usados por motoboys e entregadores. Ele funciona localmente, salva os dados em SQLite e cobre os fluxos principais de balcão: cadastro de produtos, venda rápida, atualização de estoque e um painel simples do negócio.

O projeto foi feito como app de portfólio usando uma stack desktop, não apenas uma interface web. A ideia foi praticar persistência local, integrar uma UI React com comandos Tauri e manter o código organizado por módulos.

## Problema de Negócio

Pequenas lojas muitas vezes controlam vendas e estoque de forma manual, usando papel, planilhas ou ferramentas separadas. Isso facilita vender sem conferir saldo, perder o controle de produtos com estoque baixo ou gastar mais tempo no fechamento do dia.

Este app ajuda a centralizar cadastro de produtos, vendas e controle de estoque localmente. Ele não depende de backend remoto, então pode funcionar como um sistema simples de caixa para operação de balcão.

## Funcionalidades

- CRUD de produtos com nome, SKU, categoria, preços, estoque e status ativo.
- Busca de produtos por nome, SKU ou categoria.
- Fluxo de caixa/carrinho com quantidade, desconto e forma de pagamento.
- Validação de estoque antes de finalizar a venda.
- Baixa automática de estoque depois de cada venda.
- Ajuste manual de estoque com campo de motivo.
- Histórico recente de movimentações de estoque.
- Painel com vendas do dia, faturamento, produtos ativos, estoque baixo, produtos mais vendidos e vendas recentes.
- Dados iniciais com produtos realistas da loja.

## Tecnologias Utilizadas

- Tauri
- React
- TypeScript
- Rust
- SQLite com `rusqlite`
- Recharts
- Lucide React

## Arquitetura

O frontend é organizado por funcionalidade, enquanto o backend Tauri separa comandos, repositórios, modelos e configuração do banco de dados.

```text
src/
  app/
  assets/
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

A UI em React chama comandos Tauri com `invoke`. Os comandos mantêm a camada de ponte pequena e delegam as regras para os repositórios em Rust. Os repositórios validam entradas, executam consultas SQLite e cuidam das regras de venda e estoque.

## Banco de Dados Local

O app cria um banco SQLite local na primeira execução, dentro da pasta de dados da aplicação Tauri. O arquivo atual do banco se chama `loja_motoboy_sd.sqlite`.

Tabelas principais:

- `products`
- `sales`
- `sale_items`
- `stock_movements`

O app também insere produtos iniciais quando o banco está vazio. Arquivos de banco gerados em runtime ficam ignorados pelo Git.

## Screenshots

As capturas estão planejadas para a página de portfólio. Caminhos sugeridos:

- `docs/screenshots/dashboard.png`
- `docs/screenshots/pos.png`
- `docs/screenshots/products.png`
- `docs/screenshots/stock.png`

## Como Rodar o Projeto

Pré-requisitos:

- Node.js
- Rust
- Dependências de sistema do Tauri para o seu sistema operacional

Instale as dependências:

```bash
npm install
```

Rode o app desktop em desenvolvimento:

```bash
npm run tauri:dev
```

Rode apenas o frontend Vite:

```bash
npm run dev
```

## Como Gerar o Instalador

```bash
npm run tauri:build
```

Os arquivos de build são gerados em:

```text
src-tauri/target/release/bundle
```

## Estrutura do Projeto

```text
src/app                 Estrutura principal do app e navegação
src/components          Componentes de UI compartilhados
src/features/dashboard  Tela do painel do negócio
src/features/products   Tela e formulário de produtos
src/features/sales      Fluxo de caixa/carrinho
src/features/stock      Saldo e histórico de estoque
src/lib                 Wrapper da API Tauri
src/types               Tipos de domínio em TypeScript
src/utils               Helpers de formatação
src-tauri/src/commands  Handlers dos comandos Tauri
src-tauri/src/database  Conexão SQLite, migrations e seed
src-tauri/src/models    Modelos em Rust
src-tauri/src/repositories Consultas SQLite e regras de negócio
```

## O que Eu Pratiquei

- Desenvolvimento de app desktop com Tauri
- UI com React e TypeScript
- Persistência local com SQLite
- CRUD de produtos
- Fluxo de caixa/carrinho
- Controle de estoque
- Dashboard básico do negócio
- Organização de projeto
- Fluxo Git e commits convencionais

## Melhorias Futuras

- Exportação de relatórios
- Suporte a leitor de código de barras
- Autenticação de usuários
- Backup/restauração do banco de dados
- Gráficos melhores
- Imagens dos produtos
- Integração com impressora

## Licença

Ainda não foi adicionado um arquivo de licença. Adicione um `LICENSE` antes de reutilizar ou distribuir este projeto.
