import { Minus, Plus, Search, ShoppingCart, Trash2 } from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState, ErrorState, LoadingState } from "../../components/StatusMessage";
import { useAsyncData } from "../../hooks/useAsyncData";
import { api } from "../../lib/api";
import type { PaymentMethod, Product, SaleReceipt } from "../../types/domain";
import { formatCurrency, paymentMethodLabels } from "../../utils/formatters";

interface CartItem {
  product: Product;
  quantity: number;
}

const paymentMethods: PaymentMethod[] = ["CASH", "CREDIT_CARD", "DEBIT_CARD", "PIX"];

export function SalesPage() {
  const [search, setSearch] = useState("");
  const [cart, setCart] = useState<CartItem[]>([]);
  const [discount, setDiscount] = useState("0");
  const [paymentMethod, setPaymentMethod] = useState<PaymentMethod>("PIX");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [lastReceipt, setLastReceipt] = useState<SaleReceipt | null>(null);

  const { data: products, loading, error: productError, reload } = useAsyncData(
    () => api.searchSaleProducts(search),
    [search]
  );

  const subtotal = useMemo(
    () => cart.reduce((sum, item) => sum + item.product.sale_price * item.quantity, 0),
    [cart]
  );
  const numericDiscount = Number(discount) || 0;
  const total = Math.max(subtotal - numericDiscount, 0);

  const addToCart = (product: Product) => {
    setError(null);
    setLastReceipt(null);
    setCart((current) => {
      const existing = current.find((item) => item.product.id === product.id);
      if (existing) {
        if (existing.quantity + 1 > product.stock_quantity) {
          setError(`Estoque insuficiente para ${product.name}.`);
          return current;
        }
        return current.map((item) =>
          item.product.id === product.id ? { ...item, quantity: item.quantity + 1 } : item
        );
      }
      if (product.stock_quantity <= 0) {
        setError(`Produto ${product.name} sem estoque.`);
        return current;
      }
      return [...current, { product, quantity: 1 }];
    });
  };

  const updateQuantity = (productId: number, delta: number) => {
    setError(null);
    setCart((current) =>
      current
        .map((item) => {
          if (item.product.id !== productId) {
            return item;
          }
          const nextQuantity = item.quantity + delta;
          if (nextQuantity > item.product.stock_quantity) {
            setError(`Estoque maximo disponivel: ${item.product.stock_quantity}.`);
            return item;
          }
          return { ...item, quantity: nextQuantity };
        })
        .filter((item) => item.quantity > 0)
    );
  };

  const removeFromCart = (productId: number) => {
    setCart((current) => current.filter((item) => item.product.id !== productId));
  };

  const finishSale = async () => {
    setError(null);
    setLastReceipt(null);

    if (cart.length === 0) {
      setError("Adicione pelo menos um produto ao carrinho.");
      return;
    }
    if (numericDiscount < 0 || numericDiscount > subtotal) {
      setError("Desconto nao pode ser negativo nem maior que o subtotal.");
      return;
    }

    try {
      setSaving(true);
      const receipt = await api.createSale({
        items: cart.map((item) => ({ product_id: item.product.id, quantity: item.quantity })),
        discount: numericDiscount,
        payment_method: paymentMethod
      });
      setCart([]);
      setDiscount("0");
      setLastReceipt(receipt);
      await reload();
    } catch (error) {
      setError(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  };

  return (
    <section className="page">
      <div className="page-title-row">
        <div>
          <h2>Caixa</h2>
          <p>Venda rapida com baixa automatica de estoque.</p>
        </div>
      </div>

      <div className="pos-grid">
        <article className="panel product-picker">
          <div className="panel-header">
            <div>
              <h3>Buscar produto</h3>
              <span>Nome, SKU ou categoria</span>
            </div>
          </div>
          <div className="search-field">
            <Search size={18} />
            <input
              placeholder="Ex: capacete, BAG-DEL-45, luvas"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
            />
          </div>

          {loading ? (
            <LoadingState />
          ) : productError ? (
            <ErrorState title="Erro ao buscar produtos" description={productError} />
          ) : !products || products.length === 0 ? (
            <EmptyState title="Nenhum produto disponivel" description="Confira o cadastro e o estoque." />
          ) : (
            <div className="product-results">
              {products.map((product) => (
                <button
                  key={product.id}
                  type="button"
                  className="product-tile"
                  onClick={() => addToCart(product)}
                  disabled={product.stock_quantity <= 0}
                >
                  <div>
                    <strong>{product.name}</strong>
                    <span>{product.sku} · {product.category}</span>
                  </div>
                  <div className="tile-price">
                    <strong>{formatCurrency(product.sale_price)}</strong>
                    <span className={product.stock_quantity <= product.minimum_stock ? "danger-text" : ""}>
                      {product.stock_quantity} un.
                    </span>
                  </div>
                </button>
              ))}
            </div>
          )}
        </article>

        <article className="panel cart-panel">
          <div className="panel-header">
            <div>
              <h3>Carrinho</h3>
              <span>{cart.length} item(ns) na venda atual</span>
            </div>
            <ShoppingCart size={21} />
          </div>

          {cart.length === 0 ? (
            <EmptyState title="Carrinho vazio" description="Selecione produtos para iniciar uma venda." />
          ) : (
            <div className="cart-list">
              {cart.map((item) => (
                <div className="cart-item" key={item.product.id}>
                  <div>
                    <strong>{item.product.name}</strong>
                    <span>{formatCurrency(item.product.sale_price)} cada</span>
                  </div>
                  <div className="quantity-control">
                    <button type="button" onClick={() => updateQuantity(item.product.id, -1)} aria-label="Diminuir">
                      <Minus size={15} />
                    </button>
                    <strong>{item.quantity}</strong>
                    <button type="button" onClick={() => updateQuantity(item.product.id, 1)} aria-label="Aumentar">
                      <Plus size={15} />
                    </button>
                  </div>
                  <strong>{formatCurrency(item.product.sale_price * item.quantity)}</strong>
                  <button className="icon-button danger" type="button" onClick={() => removeFromCart(item.product.id)}>
                    <Trash2 size={16} />
                  </button>
                </div>
              ))}
            </div>
          )}

          <div className="checkout-box">
            <label>
              Desconto
              <input
                type="number"
                min="0"
                step="0.01"
                value={discount}
                onChange={(event) => setDiscount(event.target.value)}
              />
            </label>
            <div className="payment-grid">
              {paymentMethods.map((method) => (
                <button
                  key={method}
                  type="button"
                  className={paymentMethod === method ? "selected" : ""}
                  onClick={() => setPaymentMethod(method)}
                >
                  {paymentMethodLabels[method]}
                </button>
              ))}
            </div>
            <div className="totals">
              <span>
                Subtotal <strong>{formatCurrency(subtotal)}</strong>
              </span>
              <span>
                Desconto <strong>{formatCurrency(numericDiscount)}</strong>
              </span>
              <span className="grand-total">
                Total <strong>{formatCurrency(total)}</strong>
              </span>
            </div>
            {error ? <div className="form-error">{error}</div> : null}
            {lastReceipt ? (
              <div className="success-message">
                Venda {lastReceipt.sale.sale_number} finalizada em {formatCurrency(lastReceipt.sale.total)}.
              </div>
            ) : null}
            <button className="finish-button" type="button" disabled={saving || cart.length === 0} onClick={finishSale}>
              {saving ? "Finalizando..." : "Finalizar Venda"}
            </button>
          </div>
        </article>
      </div>
    </section>
  );
}
