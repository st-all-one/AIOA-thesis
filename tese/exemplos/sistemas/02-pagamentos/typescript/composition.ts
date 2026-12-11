import { DeclaredListener, EventBus, FixedClock, FixedIds, MemoryReceipts, Sha256 } from "./adapter.ts";
import { isError, recordReceived, type Decision, type Ports } from "./record_received.ts";
import { EVENT, OPERATION, SCHEMA, unmatched, type AppError, type InvoiceIssued } from "./contract.ts";

export class Runtime {
  readonly bus = new EventBus();
  readonly receipts = new MemoryReceipts();
  readonly ports: Ports;

  constructor() {
    this.ports = {
      listener: new DeclaredListener(),
      receipts: this.receipts,
      clock: new FixedClock(),
      ids: new FixedIds(),
      hasher: new Sha256(),
    };
    this.bus.subscribe((invoice) => {
      recordReceived(SCHEMA, EVENT, OPERATION, invoice, this.ports);
    });
  }

  dispatch(schema: string, event: string, operation: string, invoice: InvoiceIssued): Decision {
    return recordReceived(schema, event, operation, invoice, this.ports);
  }

  unmatched() {
    return unmatched();
  }
}

export function isFailure(value: Decision): value is AppError {
  return isError(value);
}
