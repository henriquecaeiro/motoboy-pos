import { FormEvent, useMemo, useState } from "react";
import { Save } from "lucide-react";
import { Modal } from "../../components/Modal";
import type { Product, ProductInput } from "../../types/domain";
import { categories } from "../../utils/formatters";

interface ProductFormModalProps {
  product?: Product | null;
  onClose: () => void;
  onSave: (input: ProductInput) => Promise<void>;
}

const emptyForm = {
  name: "",
  sku: "",
  category: categories[0],
  description: "",
  cost_price: "0",
  sale_price: "0",
  stock_quantity: "0",
  minimum_stock: "0",
  active: true
};

export function ProductFormModal({ product, onClose, onSave }: ProductFormModalProps) {
  const initialForm = useMemo(
    () =>
      product
        ? {
            name: product.name,
            sku: product.sku,
            category: product.category,
            description: product.description,
            cost_price: String(product.cost_price),
            sale_price: String(product.sale_price),
            stock_quantity: String(product.stock_quantity),
            minimum_stock: String(product.minimum_stock),
            active: product.active
          }
        : emptyForm,
    [product]
  );

  const [form, setForm] = useState(initialForm);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);

    const input: ProductInput = {
      name: form.name.trim(),
      sku: form.sku.trim(),
      category: form.category.trim(),
      description: form.description.trim(),
      cost_price: Number(form.cost_price),
      sale_price: Number(form.sale_price),
      stock_quantity: Number(form.stock_quantity),
      minimum_stock: Number(form.minimum_stock),
      active: form.active
    };

    if (!input.name) {
      setError("Nome do produto e obrigatorio.");
      return;
    }
    if (input.sale_price <= 0) {
      setError("Preco de venda precisa ser maior que zero.");
      return;
    }
    if (input.cost_price < 0 || input.stock_quantity < 0 || input.minimum_stock < 0) {
      setError("Precos e quantidades nao podem ser negativos.");
      return;
    }

    try {
      setSaving(true);
      await onSave(input);
      onClose();
    } catch (error) {
      setError(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal title={product ? "Editar Produto" : "Novo Produto"} onClose={onClose}>
      <form className="form-grid" onSubmit={handleSubmit}>
        <label>
          Nome
          <input value={form.name} onChange={(event) => setForm({ ...form, name: event.target.value })} />
        </label>
        <label>
          SKU/Codigo
          <input value={form.sku} onChange={(event) => setForm({ ...form, sku: event.target.value })} />
        </label>
        <label>
          Categoria
          <select value={form.category} onChange={(event) => setForm({ ...form, category: event.target.value })}>
            {categories.map((category) => (
              <option key={category} value={category}>
                {category}
              </option>
            ))}
          </select>
        </label>
        <label>
          Preco de custo
          <input
            type="number"
            min="0"
            step="0.01"
            value={form.cost_price}
            onChange={(event) => setForm({ ...form, cost_price: event.target.value })}
          />
        </label>
        <label>
          Preco de venda
          <input
            type="number"
            min="0.01"
            step="0.01"
            value={form.sale_price}
            onChange={(event) => setForm({ ...form, sale_price: event.target.value })}
          />
        </label>
        <label>
          Estoque
          <input
            type="number"
            min="0"
            step="1"
            value={form.stock_quantity}
            onChange={(event) => setForm({ ...form, stock_quantity: event.target.value })}
          />
        </label>
        <label>
          Estoque minimo
          <input
            type="number"
            min="0"
            step="1"
            value={form.minimum_stock}
            onChange={(event) => setForm({ ...form, minimum_stock: event.target.value })}
          />
        </label>
        <label className="toggle-line">
          <input
            type="checkbox"
            checked={form.active}
            onChange={(event) => setForm({ ...form, active: event.target.checked })}
          />
          Produto ativo
        </label>
        <label className="full">
          Descricao
          <textarea value={form.description} onChange={(event) => setForm({ ...form, description: event.target.value })} />
        </label>
        {error ? <div className="form-error full">{error}</div> : null}
        <div className="modal-actions full">
          <button className="ghost-button" type="button" onClick={onClose}>
            Cancelar
          </button>
          <button className="primary-button" type="submit" disabled={saving}>
            <Save size={17} />
            {saving ? "Salvando..." : "Salvar Produto"}
          </button>
        </div>
      </form>
    </Modal>
  );
}
