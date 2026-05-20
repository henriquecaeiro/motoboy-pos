import { AlertTriangle, ClipboardList, Search, SlidersHorizontal } from "lucide-react";
import { FormEvent, useState } from "react";
import { Modal } from "../../components/Modal";
import { EmptyState, ErrorState, LoadingState } from "../../components/StatusMessage";
import { useAsyncData } from "../../hooks/useAsyncData";
import { api } from "../../lib/api";
import type { Product } from "../../types/domain";
import { formatDateTime } from "../../utils/formatters";

interface AdjustmentModalProps {
  product: Product;
  onClose: () => void;
  onSave: () => Promise<void>;
}

function AdjustmentModal({ product, onClose, onSave }: AdjustmentModalProps) {
  const [newQuantity, setNewQuantity] = useState(String(product.stock_quantity));
  const [reason, setReason] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);

    const parsedQuantity = Number(newQuantity);
    if (parsedQuantity < 0) {
      setError("A nova quantidade nao pode ser negativa.");
      return;
    }
    if (!reason.trim()) {
      setError("Informe o motivo do ajuste.");
      return;
    }

    try {
      setSaving(true);
      await api.adjustStock({
        product_id: product.id,
        new_quantity: parsedQuantity,
        reason: reason.trim()
      });
      await onSave();
      onClose();
    } catch (error) {
      setError(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal title="Ajustar Estoque" onClose={onClose}>
      <form className="form-grid" onSubmit={submit}>
        <div className="stock-adjust-summary full">
          <strong>{product.name}</strong>
          <span>Estoque atual: {product.stock_quantity} un.</span>
        </div>
        <label>
          Nova quantidade
          <input
            type="number"
            min="0"
            step="1"
            value={newQuantity}
            onChange={(event) => setNewQuantity(event.target.value)}
          />
        </label>
        <label className="full">
          Motivo do ajuste
          <textarea value={reason} onChange={(event) => setReason(event.target.value)} />
        </label>
        {error ? <div className="form-error full">{error}</div> : null}
        <div className="modal-actions full">
          <button className="ghost-button" type="button" onClick={onClose}>
            Cancelar
          </button>
          <button className="primary-button" type="submit" disabled={saving}>
            <SlidersHorizontal size={17} />
            {saving ? "Ajustando..." : "Ajustar Estoque"}
          </button>
        </div>
      </form>
    </Modal>
  );
}

export function StockPage() {
  const [search, setSearch] = useState("");
  const [selectedProduct, setSelectedProduct] = useState<Product | null>(null);
  const stock = useAsyncData(() => api.listStock(search), [search]);
  const movements = useAsyncData(() => api.listStockMovements(), []);

  const reloadAll = async () => {
    await Promise.all([stock.reload(), movements.reload()]);
  };

  return (
    <section className="page">
      <div className="page-title-row">
        <div>
          <h2>Estoque</h2>
          <p>Controle de saldo, alertas e movimentacoes locais.</p>
        </div>
      </div>

      <div className="toolbar">
        <div className="search-field">
          <Search size={18} />
          <input
            placeholder="Buscar produto no estoque"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
          />
        </div>
      </div>

      <div className="stock-grid">
        <article className="panel">
          <div className="panel-header">
            <div>
              <h3>Estoque atual</h3>
              <span>Saldos e minimo por produto</span>
            </div>
            <ClipboardList size={21} />
          </div>

          {stock.loading ? (
            <LoadingState />
          ) : stock.error ? (
            <ErrorState title="Erro ao carregar estoque" description={stock.error} />
          ) : !stock.data || stock.data.length === 0 ? (
            <EmptyState title="Nenhum produto encontrado" description="Cadastre produtos para controlar o estoque." />
          ) : (
            <table className="data-table">
              <thead>
                <tr>
                  <th>Produto</th>
                  <th>SKU</th>
                  <th className="right">Atual</th>
                  <th className="right">Minimo</th>
                  <th>Status</th>
                  <th className="right">Acoes</th>
                </tr>
              </thead>
              <tbody>
                {stock.data.map((product) => {
                  const isLow = product.stock_quantity <= product.minimum_stock;
                  return (
                    <tr key={product.id}>
                      <td>
                        <strong>{product.name}</strong>
                        <small>{product.category}</small>
                      </td>
                      <td>{product.sku}</td>
                      <td className={isLow ? "right danger-text" : "right"}>{product.stock_quantity}</td>
                      <td className="right">{product.minimum_stock}</td>
                      <td>
                        <span className={isLow ? "badge danger" : "badge success"}>
                          {isLow ? "Baixo" : "OK"}
                        </span>
                      </td>
                      <td className="right">
                        <button className="ghost-button small" type="button" onClick={() => setSelectedProduct(product)}>
                          Ajustar
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </article>

        <article className="panel">
          <div className="panel-header">
            <div>
              <h3>Movimentacoes</h3>
              <span>Historico mais recente</span>
            </div>
            <AlertTriangle size={21} />
          </div>

          {movements.loading ? (
            <LoadingState />
          ) : movements.error ? (
            <ErrorState title="Erro ao carregar movimentacoes" description={movements.error} />
          ) : !movements.data || movements.data.length === 0 ? (
            <EmptyState title="Sem movimentacoes" description="Ajustes e vendas aparecerao aqui." />
          ) : (
            <div className="movement-list">
              {movements.data.map((movement) => (
                <div className="movement-item" key={movement.id}>
                  <div>
                    <strong>{movement.product_name}</strong>
                    <span>{movement.sku} - {movement.reason}</span>
                  </div>
                  <div>
                    <span className="badge muted">{movement.movement_type}</span>
                    <strong>
                      {movement.previous_quantity} {"->"} {movement.new_quantity}
                    </strong>
                    <small>{formatDateTime(movement.created_at)}</small>
                  </div>
                </div>
              ))}
            </div>
          )}
        </article>
      </div>

      {selectedProduct ? (
        <AdjustmentModal product={selectedProduct} onClose={() => setSelectedProduct(null)} onSave={reloadAll} />
      ) : null}
    </section>
  );
}
