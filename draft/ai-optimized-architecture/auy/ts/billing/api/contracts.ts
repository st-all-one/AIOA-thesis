// Public contracts of the billing module. Nothing outside api/ exports a symbol.

export type InvoiceStatus = "issued" | "cancelled";

export interface TracePolicy {
  redactEmails: boolean;
  hash: "fnv1a32";
  sealedAt: "construction";
}

export interface Line {
  sku: string;
  description: string;
  amountMinor: number;
}

export interface Invoice {
  id: string;
  number: string;
  lines: Line[];
  totalMinor: number;
  status: InvoiceStatus;
}

// Universal by construction: every meaningful node exposes the same minimal
// meaning contract. Derivations (json, summary, trace, visual, voice, cli) read
// this shape instead of adapting a separate accessibility view.
export interface SemanticNode {
  readonly id: string;
  readonly name: string;
  readonly nature: "invoice" | "amount" | "status" | "time" | "actor" | "line" | "event";
  readonly value: string;
  readonly lang: "pt-BR";
  readonly status?: string;
  readonly alternative?: string;
}

export interface DomainEvent {
  type: string;
  at: string;
  invoiceId: string;
  actorHash: string;
  policy: Readonly<TracePolicy>;
}

export interface Clock {
  now(): string;
}

export interface IdGen {
  next(): string;
}

export interface Invoices {
  put(invoice: Invoice): void;
  get(id: string): Invoice | undefined;
  all(): Invoice[];
}

export interface EventBus {
  publish(event: DomainEvent): void;
  subscribe(handler: (event: DomainEvent) => void): void;
  snapshot(): readonly DomainEvent[];
}

export interface Telemetry {
  span<T>(name: string, fn: () => T): T;
  logEvent(name: string, fields: Record<string, unknown>): void;
}

export interface IssueInput {
  sku: string;
  amountMinor: number;
  actor?: string;
}

export interface DiscountInput {
  id: string;
  percent: number;
  actor?: string;
}

export interface CancelInput {
  id: string;
  actor?: string;
}

export interface Invoicing {
  issue(input: unknown): Invoice;
  addDiscount(input: unknown): Invoice;
  cancel(input: unknown): Invoice;
}
