
import type { Event, Invoice, StructuredError } from './contract.ts';

const none: Event = { name: '', schema: '', listeners: [], order: 0 };

export function add_discount(
  invoice: Invoice, percent: number
): [Invoice, Event] | StructuredError {
  if (!Number.isInteger(percent) || percent < 0 || percent > 100) {
    return {
      code: 'invalid.discount', message: 'Desconto fora do intervalo.',
      reproduce: 'repo run add_discount --json',
      hint: 'Informe um percentual entre 0 e 100', retryable: false,
    };
  }
  const next: Invoice = {
    ...invoice,
    discountPercent: percent,
    totalMinor: Math.floor(invoice.subtotalMinor * (100 - percent) / 100),
    status: 'discounted',
  };
  return [next, none];
}

export function isDiscounted(
  result: [Invoice, Event] | StructuredError
): result is [Invoice, Event] {
  return Array.isArray(result);
}
