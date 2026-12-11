// Named, exhaustive views of one document; replay trusts sealed trace policies.
import type { DomainEvent, Invoice } from "./contracts.ts";
import { fail } from "./errors.ts";
import type { InvoiceDoc } from "./invoice-doc.ts";

export interface ProjectionContext {
  invoice: Invoice;
  doc: InvoiceDoc;
  events: readonly DomainEvent[];
}

export interface Projection {
  run(ctx: ProjectionContext): unknown;
}

export const PROJECTION_IDS = ["json", "summary", "trace", "semantic"] as const;

export const PROJECTIONS: Record<string, Projection> = {};
export type ProjectionRun = (ctx: ProjectionContext) => unknown;

export function registerProjection(id: string, run: ProjectionRun): void {
  PROJECTIONS[id] = { run };
}

export function project(id: string, ctx: ProjectionContext): unknown {
  const projection = PROJECTIONS[id];
  if (!projection) {
    throw fail(
      "E_UNMATCHED",
      `no projection matches '${id}'`,
      `repo run op=issue_invoice --input '{"sku":"A","amountMinor":1000}' projection=${id}`,
      `valid projection: ${PROJECTION_IDS.join(", ")}`,
    );
  }
  return projection.run(ctx);
}

export interface TraceEntry {
  event: string;
  at: string;
  actorHash: string;
  policy: Readonly<{ redactEmails: boolean; hash: string; sealedAt: string }>;
  emailRedacted: boolean;
}

// Replay reads only the policy sealed into each event. CURRENT_POLICY is never consulted here.
export function replayTrace(events: readonly DomainEvent[]): TraceEntry[] {
  return events.map((event) => ({
    event: event.type,
    at: event.at,
    actorHash: event.actorHash,
    policy: event.policy,
    emailRedacted: event.policy.redactEmails,
  }));
}
