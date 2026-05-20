import type { PaymentMethod } from "../types/domain";

export const formatCurrency = (value: number) =>
  new Intl.NumberFormat("pt-BR", {
    style: "currency",
    currency: "BRL"
  }).format(value || 0);

export const formatDateTime = (value: string) =>
  new Intl.DateTimeFormat("pt-BR", {
    dateStyle: "short",
    timeStyle: "short"
  }).format(new Date(value));

export const paymentMethodLabels: Record<PaymentMethod, string> = {
  CASH: "Dinheiro",
  CREDIT_CARD: "Cartao de Credito",
  DEBIT_CARD: "Cartao de Debito",
  PIX: "PIX"
};

export const categories = [
  "Capacetes",
  "Bags de Entrega",
  "Suportes",
  "Capas de Chuva",
  "Luvas",
  "Acessorios",
  "Manutencao",
  "Seguranca"
];
