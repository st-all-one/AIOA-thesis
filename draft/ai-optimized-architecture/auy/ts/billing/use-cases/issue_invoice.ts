import type { IssueInput, Invoice } from "../api/contracts.ts";
import { fail } from "../api/errors.ts";
import { EVENTS } from "../api/events.generated.ts";
import { InvoiceDoc, hashActor, lineDoc } from "../api/invoice-doc.ts";
import { registerOperation, type OpContext } from "../api/operations.ts";

const NAME = "billing.issue_invoice";

function readInput(raw: unknown): IssueInput {
  if (typeof raw !== "object" || raw === null) {
    throw fail("E_INVALID", "issue_invoice expects an object", "repo run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":1000}'");
  }
  const input = raw as Record<string, unknown>;
  if (typeof input.sku !== "string" || input.sku.length === 0) {
    throw fail("E_INVALID", "sku must be a non-empty string", "repo run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":1000}'", "hint: use sku=A");
  }
  if (!Number.isInteger(input.amountMinor) || (input.amountMinor as number) <= 0) {
    throw fail("E_INVALID", "amountMinor must be a positive integer", "repo run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":1000}'", "hint: use amountMinor=1000");
  }
  if (input.actor !== undefined && typeof input.actor !== "string") {
    throw fail("E_INVALID", "actor must be a string", "repo run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":1000}'");
  }
  return { sku: input.sku, amountMinor: input.amountMinor as number, actor: input.actor as string | undefined };
}

// Ports arrive as arguments. No clock, id generator or repository is constructed here.
function run(ctx: OpContext, raw: unknown): Invoice {
  return ctx.telemetry.span(NAME, () => {
    const input = readInput(raw);
    const id = ctx.idGen.next();
    const at = ctx.clock.now();
    const doc = new InvoiceDoc(
      id.replace(/^INV-/, ""),
      [lineDoc(input.sku, input.sku, input.amountMinor)],
      at,
      hashActor(input.actor ?? "system"),
    ).seal();
    const invoice: Invoice = {
      id,
      number: doc.number,
      lines: doc.lines.map((line) => ({ sku: line.sku, description: line.description, amountMinor: line.amountMinor })),
      totalMinor: input.amountMinor,
      status: "issued",
    };
    ctx.invoices.put(invoice);
    ctx.bus.publish({ type: EVENTS.InvoiceIssued, at, invoiceId: id, actorHash: doc.actorHash, policy: doc.policy });
    ctx.telemetry.logEvent(NAME, { invoiceId: id });
    return invoice;
  });
}

registerOperation("issue_invoice", { terminal: true, error: "E_INVALID", run });
