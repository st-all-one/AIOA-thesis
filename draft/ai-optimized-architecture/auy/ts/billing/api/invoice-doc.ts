import type { DomainEvent, Invoice, TracePolicy } from "./contracts.ts";

export interface LineDoc {
  readonly kind: "line";
  readonly sku: string;
  readonly description: string;
  readonly amountMinor: number;
}

export interface DocNode {
  readonly kind: "invoice" | "line";
}

export function fnv1a32(input: string): string {
  let hash = 0x811c9dc5;
  for (let i = 0; i < input.length; i += 1) {
    hash ^= input.charCodeAt(i);
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash.toString(16).padStart(8, "0");
}

export function hashActor(actor: string): string {
  return fnv1a32(actor);
}

export function lineDoc(sku: string, description: string, amountMinor: number): LineDoc {
  return Object.freeze({ kind: "line" as const, sku, description, amountMinor });
}

// Mutable source of policy. Every document copies and freezes it at construction,
// so replay can only read the policy that was sealed with the trace entry.
export const CURRENT_POLICY: TracePolicy = {
  redactEmails: true,
  hash: "fnv1a32",
  sealedAt: "construction",
};

export class InvoiceDoc {
  readonly kind = "invoice" as const;
  readonly number: string;
  readonly lines: readonly LineDoc[];
  readonly at: string;
  readonly actorHash: string;
  readonly policy: Readonly<TracePolicy>;

  constructor(
    number: string,
    lines: readonly LineDoc[],
    at: string,
    actorHash: string,
    policy: TracePolicy = CURRENT_POLICY,
  ) {
    this.number = number;
    this.lines = lines.map((line) => Object.freeze({ ...line }));
    this.at = at;
    this.actorHash = actorHash;
    this.policy = Object.freeze({ ...policy });
  }

  seal(): InvoiceDoc {
    Object.freeze(this.lines);
    return Object.freeze(this);
  }

  walk(visit: (node: DocNode, depth: number) => void): void {
    visit(this, 0);
    for (const line of this.lines) visit(line, 1);
  }

  toJSON(): Record<string, unknown> {
    return {
      kind: this.kind,
      number: this.number,
      at: this.at,
      actorHash: this.actorHash,
      policy: this.policy,
      lines: this.lines.map((line) => ({ ...line })),
    };
  }
}

// A projection can rebuild the document without knowing how the use case built it.
export function docFromInvoice(invoice: Invoice, event: DomainEvent): InvoiceDoc {
  return new InvoiceDoc(
    invoice.number,
    invoice.lines.map((line) => lineDoc(line.sku, line.description, line.amountMinor)),
    event.at,
    event.actorHash,
    event.policy,
  ).seal();
}
