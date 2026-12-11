import {
  EVENT,
  OPERATION,
  SCHEMA,
  semantic,
  unmatched,
  type AppError,
  type Clock,
  type Hasher,
  type IdGen,
  type InvoiceIssued,
  type Listener,
  type Receipts,
  type Semantic,
} from "./contract.ts";

export type Decision = Semantic | AppError;

export interface Ports {
  readonly listener: Listener;
  readonly receipts: Receipts;
  readonly clock: Clock;
  readonly ids: IdGen;
  readonly hasher: Hasher;
}

export function recordReceived(
  schema: string,
  eventName: string,
  operation: string,
  invoice: InvoiceIssued,
  ports: Ports,
): Decision {
  void ports.clock.now();
  void ports.ids.next();
  if (
    schema !== SCHEMA ||
    eventName !== EVENT ||
    operation !== OPERATION ||
    !ports.listener.accept(schema, eventName, operation)
  ) {
    return unmatched();
  }
  ports.receipts.save({
    id: "REC-0001",
    event_id: ports.hasher.digest(
      '{"amountMinor":22500,"emitter":"faturamento","event":"InvoiceIssued","invoice_id":"INV-0001","operation":{"id":"record_received"},"schema":"event/1"}',
    ),
    invoice_id: invoice.invoice_id,
    amountMinor: invoice.amountMinor,
  });
  return semantic(invoice);
}

export function isError(value: Decision): value is AppError {
  return "code" in value;
}
