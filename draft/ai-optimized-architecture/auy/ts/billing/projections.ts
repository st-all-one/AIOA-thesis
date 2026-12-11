import { docFromInvoice } from "./api/invoice-doc.ts";
import { registerProjection, replayTrace } from "./api/projections.ts";
import type { ProjectionContext } from "./api/projections.ts";
import type { SemanticNode } from "./api/contracts.ts";

// Four named, exhaustive projections. An unknown id fails loudly with the valid set.
registerProjection("json", (ctx: ProjectionContext) => ({
  invoice: ctx.invoice,
  doc: docFromInvoice(ctx.invoice, ctx.events[ctx.events.length - 1] ?? {
    type: "none",
    at: "1970-01-01T00:00:00Z",
    invoiceId: ctx.invoice.id,
    actorHash: "00000000",
    policy: { redactEmails: true, hash: "fnv1a32", sealedAt: "construction" },
  }).toJSON(),
}));

registerProjection("summary", (ctx: ProjectionContext) =>
  `${ctx.invoice.number} ${ctx.invoice.status} ${ctx.invoice.totalMinor} minor`);

registerProjection("trace", (ctx: ProjectionContext) => replayTrace(ctx.events));

// Universal: one meaning per meaningful AST node, derived from the sealed doc
// plus the invoice/event data. No raw actor identity and no separate a11y view.
function semanticNodes(ctx: ProjectionContext): SemanticNode[] {
  const nodes: SemanticNode[] = [];
  const event = ctx.events[ctx.events.length - 1];
  const lang = "pt-BR" as const;
  const status = ctx.invoice.status === "cancelled" ? "cancelada" : "emitida";
  ctx.doc.walk((node, depth) => {
    if (depth === 0) {
      nodes.push({
        id: ctx.invoice.id,
        name: "Fatura",
        nature: "invoice",
        value: ctx.invoice.number,
        lang,
        status,
        alternative: `Fatura ${ctx.invoice.number} com ${ctx.invoice.lines.length} item(ns), total ${ctx.invoice.totalMinor} minor`,
      });
      nodes.push({
        id: `${ctx.invoice.id}#total`,
        name: "Total",
        nature: "amount",
        value: `${ctx.invoice.totalMinor} minor`,
        lang,
        alternative: `${ctx.invoice.totalMinor} unidades monetárias mínimas`,
      });
      nodes.push({
        id: `${ctx.invoice.id}#status`,
        name: "Estado",
        nature: "status",
        value: status,
        lang,
        status,
      });
      if (event) {
        nodes.push({
          id: `${ctx.invoice.id}#evento`,
          name: "Evento",
          nature: "event",
          value: event.type,
          lang,
          alternative: `Evento ${event.type} registrado no rastro`,
        });
        nodes.push({
          id: `${ctx.invoice.id}#momento`,
          name: "Momento",
          nature: "time",
          value: event.at,
          lang,
        });
        nodes.push({
          id: `${ctx.invoice.id}#ator`,
          name: "Ator",
          nature: "actor",
          value: event.actorHash,
          lang,
          alternative: "Identidade representada por hash; dado bruto não retido",
        });
      }
      return;
    }
    const line = ctx.invoice.lines[depth - 1];
    if (!line) return;
    nodes.push({
      id: `${ctx.invoice.id}#linha-${depth}`,
      name: "Item",
      nature: "line",
      value: `${line.description}: ${line.amountMinor} minor`,
      lang,
      alternative: `Item ${line.sku}, ${line.amountMinor} unidades monetárias mínimas`,
    });
  });
  return nodes;
}

registerProjection("semantic", (ctx: ProjectionContext) => semanticNodes(ctx));
