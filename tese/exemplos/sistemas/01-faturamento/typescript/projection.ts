
import type { Event, Invoice, Semantic, StructuredError } from './contract.ts';
import * as j from './json.ts';

export function unmatched(_operation: string): StructuredError {
  return {
    code: 'unmatched.operation',
    message: 'Operação desconhecida.',
    reproduce: 'repo run <verb> --json',
    hint: 'Operações válidas: issue_invoice, add_discount, cancel_invoice',
    retryable: false,
  };
}

export function semantic(invoice: Invoice): Semantic {
  const reais = Math.floor(invoice.totalMinor / 100);
  const cents = invoice.totalMinor % 100;
  const discount = invoice.discountPercent > 0 ? `, desconto de ${invoice.discountPercent} por cento` : '';
  return {
    id: 'billing.invoice',
    name: `Nota fiscal ${invoice.id}`,
    nature: 'money',
    value: `R$ ${reais},${String(cents).padStart(2, '0')}`,
    lang: 'pt-BR',
    status: 'saved',
    alternative: `duas linhas${discount}; total ${reais} reais`,
  };
}

export function projection(invoice: Invoice): string {
  const s = semantic(invoice);
  const count = invoice.status === 'issued' ? 1 : invoice.status === 'discounted' ? 2 : 3;
  const trace = ['issue_invoice', 'add_discount', 'cancel_invoice']
    .slice(0, count).map(j.stringify);
  const skus = invoice.lines.map((l) => j.stringify(l.sku));
  return j.pretty(j.object([
    ['semantic', j.object([
      ['id', j.stringify(s.id)], ['name', j.stringify(s.name)],
      ['nature', j.stringify(s.nature)], ['value', j.stringify(s.value)],
      ['lang', j.stringify(s.lang)], ['status', j.stringify(s.status)],
      ['alternative', j.stringify(s.alternative)],
    ], 4)],
    ['json', j.object([
      ['id', j.stringify(s.id)], ['sku', j.array(skus, 4)],
      ['totalMinor', String(invoice.totalMinor)], ['status', j.stringify(s.status)],
    ], 4)],
    ['summary', j.stringify(`${s.name} — ${s.value} — salva.`)],
    ['trace', j.array(trace, 4)],
  ], 2));
}

export function snapshot(invoice: Invoice, event: Event, operation: string): string {
  const lines = invoice.lines.map((l) => j.object([
    ['sku', j.stringify(l.sku)], ['qty', String(l.qty)], ['unitMinor', String(l.unitMinor)],
  ], 6));
  const listeners = event.listeners.map(j.stringify);
  return j.pretty(j.object([
    ['operation', j.stringify(operation)],
    ['invoice', j.object([
      ['id', j.stringify(invoice.id)], ['lines', j.array(lines, 4)],
      ['subtotalMinor', String(invoice.subtotalMinor)],
      ['discountPercent', String(invoice.discountPercent)],
      ['totalMinor', String(invoice.totalMinor)], ['status', j.stringify(invoice.status)],
    ], 2)],
    ['event', j.object([
      ['name', event.name === '' ? 'null' : j.stringify(event.name)],
      ['schema', event.schema === '' ? 'null' : j.stringify(event.schema)],
      ['listeners', j.array(listeners, 4)], ['order', String(event.order)],
    ], 2)],
    ['projections', projection(invoice).trimEnd()],
  ], 0));
}

export function errorJson(e: StructuredError): string {
  return j.pretty(j.object([
    ['code', j.stringify(e.code)], ['message', j.stringify(e.message)],
    ['reproduce', j.stringify(e.reproduce)], ['hint', j.stringify(e.hint)],
    ['retryable', e.retryable ? 'true' : 'false'],
  ], 0));
}
