
import type { Adapter } from './adapter.ts';
import type { Event, Invoice, StructuredError } from './contract.ts';

export function cancel_invoice(
  adapter: Adapter, invoice: Invoice
): [Invoice, Event] | StructuredError {
  if (invoice.status === 'cancelled') {
    return {
      code: 'invoice.conflict', message: 'Nota já cancelada.',
      reproduce: 'repo run cancel_invoice --json',
      hint: 'Cancele uma nota emitida ou com desconto', retryable: false,
    };
  }
  const next: Invoice = { ...invoice, status: 'cancelled' };
  const event: Event = {
    name: 'InvoiceCancelled', schema: 'event/1', listeners: [], order: 2,
  };
  adapter.publish(event);
  return [next, event];
}

export function isCancelled(
  result: [Invoice, Event] | StructuredError
): result is [Invoice, Event] {
  return Array.isArray(result);
}
