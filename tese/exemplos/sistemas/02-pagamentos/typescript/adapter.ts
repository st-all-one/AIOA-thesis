import { createHash } from "node:crypto";
import type { Clock, Hasher, IdGen, InvoiceIssued, Listener, Receipt, Receipts } from "./contract.ts";

export class MemoryReceipts implements Receipts {
  private readonly rows: Receipt[] = [];

  save(receipt: Receipt): boolean {
    if (this.rows.some((row) => row.event_id === receipt.event_id)) return false;
    this.rows.push(receipt);
    return true;
  }

  count(): number {
    return this.rows.length;
  }

  first(): Receipt | undefined {
    return this.rows[0];
  }
}

export class DeclaredListener implements Listener {
  accept(schema: string, event: string, operation: string): boolean {
    return schema === "event/1" && event === "InvoiceIssued" && operation === "record_received";
  }
}

export class FixedClock implements Clock {
  now(): string {
    return "2026-01-02T03:04:05Z";
  }
}

export class FixedIds implements IdGen {
  next(): string {
    return "REC-0001";
  }
}

export type Handler = (invoice: InvoiceIssued) => void;

export class EventBus {
  private readonly handlers: Handler[] = [];

  subscribe(handler: Handler): void {
    this.handlers.push(handler);
  }

  publish(invoice: InvoiceIssued): void {
    for (const handler of this.handlers) handler(invoice);
  }
}

export class Sha256 implements Hasher {
  digest(canonical: string): string {
    return createHash("sha256").update(canonical, "utf8").digest("hex");
  }
}
