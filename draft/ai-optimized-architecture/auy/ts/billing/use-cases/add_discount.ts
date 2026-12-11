// Arithmetic uses injected state and integer minor units; no ambient time.
import type { DiscountInput, Invoice } from "../api/contracts.ts";
import { fail } from "../api/errors.ts";
import { EVENTS } from "../api/events.generated.ts";
import { InvoiceDoc, hashActor, lineDoc } from "../api/invoice-doc.ts";
import { registerOperation, type OpContext } from "../api/operations.ts";

const NAME = "billing.add_discount";
const REPRODUCE = "repo run op=add_discount --input '{\"id\":\"INV-0001\",\"percent\":10}'";

function readInput(raw: unknown): DiscountInput {
  if (typeof raw !== "object" || raw === null) {
    throw fail("E_INVALID", "add_discount expects an object", REPRODUCE);
  }
  const input = raw as Record<string, unknown>;
  if (typeof input.id !== "string") throw fail("E_INVALID", "id must be a string", REPRODUCE, "hint: use id=INV-0001");
  if (!Number.isInteger(input.percent) || (input.percent as number) < 0 || (input.percent as number) > 100) {
    throw fail("E_INVALID", "percent must be an integer between 0 and 100", REPRODUCE, "hint: use percent=10");
  }
  if (input.actor !== undefined && typeof input.actor !== "string") {
    throw fail("E_INVALID", "actor must be a string", REPRODUCE);
  }
  return { id: input.id as string, percent: input.percent as number, actor: input.actor as string | undefined };
}

function run(ctx: OpContext, raw: unknown): Invoice {
  return ctx.telemetry.span(NAME, () => {
    const input = readInput(raw);
    const invoice = ctx.invoices.get(input.id);
    if (!invoice) throw fail("E_NOT_FOUND", `invoice '${input.id}' not found`, REPRODUCE, "hint: issue the invoice first");
    if (invoice.status === "cancelled") {
      throw fail("E_CONFLICT", `invoice '${input.id}' is cancelled`, REPRODUCE);
    }
    const at = ctx.clock.now();
    const totalMinor = Math.floor((invoice.totalMinor * (100 - input.percent)) / 100);
    const doc = new InvoiceDoc(
      invoice.number,
      invoice.lines.map((line) => lineDoc(line.sku, line.description, line.amountMinor)),
      at,
      hashActor(input.actor ?? "system"),
    ).seal();
    const updated: Invoice = { ...invoice, totalMinor };
    ctx.invoices.put(updated);
    ctx.bus.publish({ type: EVENTS.DiscountAdded, at, invoiceId: invoice.id, actorHash: doc.actorHash, policy: doc.policy });
    ctx.telemetry.logEvent(NAME, { invoiceId: invoice.id, percent: input.percent });
    return updated;
  });
}

registerOperation("add_discount", { terminal: true, error: "E_NOT_FOUND", run });
