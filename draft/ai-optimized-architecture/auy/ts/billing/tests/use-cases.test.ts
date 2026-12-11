import assert from "node:assert/strict";
import test from "node:test";
import "../composition.ts";
import type { Invoice } from "../api/contracts.ts";
import { CURRENT_POLICY, InvoiceDoc, docFromInvoice, fnv1a32, hashActor, lineDoc } from "../api/invoice-doc.ts";
import { dispatch, type OpContext } from "../api/operations.ts";
import { project, replayTrace } from "../api/projections.ts";
import { makeAdapters } from "../api/registry.ts";
import { RecordingTelemetry } from "../api/telemetry.ts";
function context(): { ctx: OpContext; telemetry: RecordingTelemetry } {
  const telemetry = new RecordingTelemetry();
  return { ctx: { ...makeAdapters(), telemetry }, telemetry };
}

function errorCode(error: unknown): string | undefined {
  if (typeof error === "object" && error !== null && "code" in error && typeof error.code === "string") return error.code;
  return undefined;
}

function errorHint(error: unknown): string | undefined {
  if (typeof error === "object" && error !== null && "hint" in error && typeof error.hint === "string") return error.hint;
  return undefined;
}

test("issue_invoice is deterministic and fully injected", () => {
  const { ctx, telemetry } = context();
  const invoice = dispatch("issue_invoice", ctx, { sku: "A", amountMinor: 1000 }) as Invoice;
  assert.deepEqual(invoice, {
    id: "INV-0001",
    number: "0001",
    lines: [{ sku: "A", description: "A", amountMinor: 1000 }],
    totalMinor: 1000,
    status: "issued",
  });
  assert.deepEqual(telemetry.spans, ["billing.issue_invoice"]);
  assert.deepEqual(telemetry.events, ["billing.issue_invoice"]);
  const events = ctx.bus.snapshot();
  assert.equal(events.length, 1);
  assert.equal(events[0].type, "InvoiceIssued");
  assert.equal(events[0].at, "2026-01-02T03:04:05Z");
  assert.equal(events[0].actorHash, fnv1a32("system"));
  assert.ok(Object.isFrozen(events[0].policy));
});

test("discount and cancel are ordered, with structured conflicts", () => {
  const { ctx, telemetry } = context();
  dispatch("issue_invoice", ctx, { sku: "A", amountMinor: 1000 });
  const discounted = dispatch("add_discount", ctx, { id: "INV-0001", percent: 10 }) as Invoice;
  assert.equal(discounted.totalMinor, 900);
  const cancelled = dispatch("cancel_invoice", ctx, { id: "INV-0001" }) as Invoice;
  assert.equal(cancelled.status, "cancelled");
  assert.deepEqual(telemetry.spans, [
    "billing.issue_invoice", "billing.add_discount", "billing.cancel_invoice",
  ]);
  assert.deepEqual(telemetry.events, [...telemetry.spans]);
  assert.deepEqual(ctx.bus.snapshot().map((event) => event.type), [
    "InvoiceIssued", "DiscountAdded", "InvoiceCancelled",
  ]);
  assert.throws(() => dispatch("cancel_invoice", ctx, { id: "INV-0001" }), (error: unknown) =>
    errorCode(error) === "E_CONFLICT");
  assert.throws(() => dispatch("add_discount", ctx, { id: "INV-9999", percent: 10 }), (error: unknown) =>
    errorCode(error) === "E_NOT_FOUND");
});

test("the AST seals its nodes and walks them exhaustively", () => {
  const doc = new InvoiceDoc("0001", [lineDoc("A", "A", 1000)], "2026-01-02T03:04:05Z", hashActor("system")).seal();
  assert.ok(Object.isFrozen(doc));
  assert.ok(Object.isFrozen(doc.lines[0]));
  const visited: string[] = [];
  doc.walk((node, depth) => visited.push(`${node.kind}@${depth}`));
  assert.deepEqual(visited, ["invoice@0", "line@1"]);
});

test("trace replay uses the policy sealed with the entry", () => {
  const doc = new InvoiceDoc("0001", [lineDoc("A", "A", 1000)], "2026-01-02T03:04:05Z", hashActor("system")).seal();
  const event = {
    type: "InvoiceIssued", at: doc.at, invoiceId: "INV-0001",
    actorHash: doc.actorHash, policy: doc.policy,
  };
  CURRENT_POLICY.redactEmails = false;
  try {
    const entries = replayTrace([event]);
    assert.equal(entries[0].emailRedacted, true);
    assert.deepEqual(entries[0].policy, { redactEmails: true, hash: "fnv1a32", sealedAt: "construction" });
  } finally {
    CURRENT_POLICY.redactEmails = true;
  }
});

test("unknown projection ids fail with the closed set", () => {
  const { ctx } = context();
  const invoice = dispatch("issue_invoice", ctx, { sku: "A", amountMinor: 1000 }) as Invoice;
  const events = ctx.bus.snapshot();
  assert.throws(() => project("xml", { invoice, events, doc: new InvoiceDoc("0001", [], "t", "h").seal() }),
    (error: unknown) => errorCode(error) === "E_UNMATCHED" && Boolean(errorHint(error)?.includes("json, summary, trace, semantic")));
});

test("semantic projection is deterministic, universal and PII-free", () => {
  const first = context();
  const second = context();
  const input = { sku: "A", amountMinor: 1000, actor: "alice@example.com" };
  const invoice = dispatch("issue_invoice", first.ctx, input) as Invoice;
  const repeated = dispatch("issue_invoice", second.ctx, input) as Invoice;
  const contextFor = (ctx: OpContext, value: Invoice) => ({
    invoice: value,
    events: ctx.bus.snapshot(),
    doc: docFromInvoice(value, ctx.bus.snapshot()[0]),
  });
  const nodes = project("semantic", contextFor(first.ctx, invoice));
  assert.deepEqual(nodes, project("semantic", contextFor(second.ctx, repeated)));
  assert.ok(Array.isArray(nodes));
  const list = nodes as Array<Record<string, unknown>>;
  assert.deepEqual(list.map((node) => node.nature), ["invoice", "amount", "status", "event", "time", "actor", "line"]);
  for (const node of list) {
    assert.ok(Object.keys(node).every((key) => ["id", "name", "nature", "value", "lang", "status", "alternative"].includes(key)));
    assert.ok("id" in node && "name" in node && "nature" in node && "value" in node && "lang" in node);
    assert.equal(node.lang, "pt-BR");
    assert.equal(typeof node.id, "string");
    assert.equal(typeof node.name, "string");
    assert.equal(typeof node.value, "string");
  }
  assert.equal(JSON.stringify(nodes).includes("alice@example.com"), false);
  assert.equal(JSON.stringify(nodes).includes("alice"), false);
});
