// No Clock, IdGen or repository is created here; all ports arrive in ctx.
import type { CancelInput, Invoice } from "../api/contracts.ts";
import { fail } from "../api/errors.ts";
import { EVENTS } from "../api/events.generated.ts";
import { InvoiceDoc, hashActor, lineDoc } from "../api/invoice-doc.ts";
import { registerOperation, type OpContext } from "../api/operations.ts";

const NAME = "billing.cancel_invoice";
const REPRODUCE = "repo run op=cancel_invoice --input '{\"id\":\"INV-0001\"}'";

function readInput(raw: unknown): CancelInput {
  if (typeof raw !== "object" || raw === null || typeof (raw as Record<string, unknown>).id !== "string") {
    throw fail("E_INVALID", "cancel_invoice expects an object with id", REPRODUCE, "hint: use id=INV-0001");
  }
  const input = raw as Record<string, unknown>;
  if (input.actor !== undefined && typeof input.actor !== "string") {
    throw fail("E_INVALID", "actor must be a string", REPRODUCE);
  }
  return { id: input.id as string, actor: input.actor as string | undefined };
}

function run(ctx: OpContext, raw: unknown): Invoice {
  return ctx.telemetry.span(NAME, () => {
    const input = readInput(raw);
    const invoice = ctx.invoices.get(input.id);
    if (!invoice) throw fail("E_NOT_FOUND", `invoice '${input.id}' not found`, REPRODUCE, "hint: issue the invoice first");
    if (invoice.status === "cancelled") {
      throw fail("E_CONFLICT", `invoice '${input.id}' is already cancelled`, REPRODUCE);
    }
    const at = ctx.clock.now();
    const doc = new InvoiceDoc(
      invoice.number,
      invoice.lines.map((line) => lineDoc(line.sku, line.description, line.amountMinor)),
      at,
      hashActor(input.actor ?? "system"),
    ).seal();
    const cancelled: Invoice = { ...invoice, status: "cancelled" };
    ctx.invoices.put(cancelled);
    ctx.bus.publish({ type: EVENTS.InvoiceCancelled, at, invoiceId: invoice.id, actorHash: doc.actorHash, policy: doc.policy });
    ctx.telemetry.logEvent(NAME, { invoiceId: invoice.id });
    return cancelled;
  });
}

registerOperation("cancel_invoice", { terminal: true, error: "E_CONFLICT", run });
