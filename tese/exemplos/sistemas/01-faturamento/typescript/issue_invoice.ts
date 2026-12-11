
import type { Adapter } from './adapter.ts';
import type { Event, Invoice, StructuredError } from './contract.ts';

export function issue_invoice(adapter: Adapter): [Invoice, Event] | StructuredError {
  const lines = [
    { sku: 'A', qty: 2, unitMinor: 10000 },
    { sku: 'B', qty: 1, unitMinor: 5000 },
  ];
  const subtotalMinor = lines.reduce((sum, l) => sum + l.qty * l.unitMinor, 0);
  const invoice: Invoice = {
    id: adapter.newId(), lines, subtotalMinor,
    discountPercent: 0, totalMinor: subtotalMinor, status: 'issued',
  };
  const event: Event = {
    name: 'InvoiceIssued', schema: 'event/1',
    listeners: ['payments.record_received'], order: 1,
  };
  adapter.publish(event);
  return [invoice, event];
}

export function isIssued(result: [Invoice, Event] | StructuredError): result is [Invoice, Event] {
  return Array.isArray(result);
}
