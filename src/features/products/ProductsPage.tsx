import { Edit3, PackagePlus, Search, ShieldOff } from "lucide-react";
import { useState } from "react";
import { EmptyState, ErrorState, LoadingState } from "../../components/StatusMessage";
import { useAsyncData } from "../../hooks/useAsyncData";
import { api } from "../../lib/api";
import type { Product, ProductInput } from "../../types/domain";
import { formatCurrency } from "../../utils/formatters";
import { ProductFormModal } from "./ProductFormModal";

export function ProductsPage() {
  const [search, setSearch] = useState("");
  const [editingProduct, setEditingProduct] = useState<Product | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const { data, loading, error, reload } = useAsyncData(() => api.listProducts(search), [search]);

  const handleSave = async (input: ProductInput) => {
    if (editingProduct) {
      await api.updateProduct(editingProduct.id, input);
    } else {
      await api.createProduct(input);
    }
    await reload();
  };

  const handleDeactivate = async (product: Product) => {
    const confirmed = window.confirm(`Desativar o produto "${product.name}"?`);
    if (!confirmed) {
      return;
    }
    await api.deactivateProduct(product.id);
    await reload();
  };

  return (
    <section className="page">
      <div className="page-title-row">
        <div>
          <h2>Produtos</h2>
          <p>Cadastro, precificacao e disponibilidade dos itens da loja.</p>
        </div>
        <button
          className="primary-button"
          type="button"
          onClick={() => {
            setEditingProduct(null);
            setModalOpen(true);
          }}
        >
          <PackagePlus size={18} />
          Novo Produto
        </button>
      </div>

      <div className="toolbar">
        <div className="search-field">
          <Search size={18} />
          <input
            placeholder="Buscar por nome, SKU ou categoria"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
          />
        </div>
      </div>

      <article className="panel">
        {loading ? (
          <LoadingState />
        ) : error ? (
          <ErrorState title="Erro ao carregar produtos" description={error} />
        ) : !data || data.length === 0 ? (
          <EmptyState title="Nenhum produto encontrado" description="Cadastre um produto para iniciar o catalogo." />
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>Produto</th>
                <th>SKU</th>
                <th>Categoria</th>
                <th className="right">Custo</th>
                <th className="right">Venda</th>
                <th className="right">Estoque</th>
                <th>Status</th>
                <th className="right">Acoes</th>
              </tr>
            </thead>
            <tbody>
              {data.map((product) => (
                <tr key={product.id} className={!product.active ? "muted-row" : ""}>
                  <td>
                    <strong>{product.name}</strong>
                    <small>{product.description}</small>
                  </td>
                  <td>{product.sku}</td>
                  <td>{product.category}</td>
                  <td className="right">{formatCurrency(product.cost_price)}</td>
                  <td className="right">{formatCurrency(product.sale_price)}</td>
                  <td className={product.stock_quantity <= product.minimum_stock ? "right danger-text" : "right"}>
                    {product.stock_quantity}
                  </td>
                  <td>
                    <span className={product.active ? "badge success" : "badge muted"}>
                      {product.active ? "Ativo" : "Inativo"}
                    </span>
                  </td>
                  <td className="right action-cell">
                    <button
                      className="icon-button"
                      type="button"
                      aria-label="Editar produto"
                      onClick={() => {
                        setEditingProduct(product);
                        setModalOpen(true);
                      }}
                    >
                      <Edit3 size={17} />
                    </button>
                    <button
                      className="icon-button danger"
                      type="button"
                      aria-label="Desativar produto"
                      disabled={!product.active}
                      onClick={() => handleDeactivate(product)}
                    >
                      <ShieldOff size={17} />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </article>

      {modalOpen ? (
        <ProductFormModal
          product={editingProduct}
          onClose={() => setModalOpen(false)}
          onSave={handleSave}
        />
      ) : null}
    </section>
  );
}
