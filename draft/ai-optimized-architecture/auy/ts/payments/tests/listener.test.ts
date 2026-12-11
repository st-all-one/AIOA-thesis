import assert from "node:assert/strict";
import test from "node:test";
import type { DomainEvent, EventBus, TracePolicy } from "../../billing/api/contracts.ts";
import { EVENTS } from "../../billing/api/events.generated.ts";
import { wirePayments } from "../api/registry.ts";
import "../composition.ts";

const POLICY: Readonly<TracePolicy> = Object.freeze({
  redactEmails: true, hash: "fnv1a32", sealedAt: "construction",
});

function fakeBus(): EventBus {
  const handlers: Array<(event: DomainEvent) => void> = [];
  return {
    publish(event: DomainEvent): void { for (const handler of handlers) handler(event); },
    subscribe(handler: (event: DomainEvent) => void): void { handlers.push(handler); },
    snapshot(): readonly DomainEvent[] { return []; },
  };
}

function event(type: string, invoiceId: string, at: string): DomainEvent {
  return { type, invoiceId, at, actorHash: "00000000", policy: POLICY };
}

test("listener keeps only InvoiceIssued and stores no e-mail", () => {
  const bus = fakeBus();
  const payments = wirePayments(bus);
  bus.publish(event(EVENTS.InvoiceIssued, "INV-0001", "2026-01-02T03:04:05Z"));
  bus.publish(event(EVENTS.DiscountAdded, "INV-0001", "2026-01-02T03:04:06Z"));
  bus.publish(event("unknown.event", "INV-0002", "2026-01-02T03:04:07Z"));
  assert.deepEqual(payments.received(), [{ invoiceId: "INV-0001", at: "2026-01-02T03:04:05Z" }]);
  assert.equal(JSON.stringify(payments.received()).includes("@", 0), false);
});

test("received returns a copy, so callers cannot mutate the store", () => {
  const bus = fakeBus();
  const payments = wirePayments(bus);
  bus.publish(event(EVENTS.InvoiceIssued, "INV-0002", "2026-01-02T03:04:05Z"));
  const received = payments.received();
  received[0].invoiceId = "tampered";
  assert.equal(payments.received()[0].invoiceId, "INV-0002");
});
