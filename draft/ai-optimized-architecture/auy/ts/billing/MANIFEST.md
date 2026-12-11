---
id: billing
token: billing
public.contracts: api/contracts.ts, api/errors.ts, api/invoice-doc.ts, api/operations.ts, api/projections.ts, api/registry.ts, api/telemetry.ts, api/events.generated.ts
public.events: InvoiceIssued, DiscountAdded, InvoiceCancelled
data.tables: billing.invoices
commands.test: repo test module=billing
commands.verify: repo verify module=billing
commands.context: repo ctx module=billing
read_first: api/contracts.ts, api/registry.ts, use-cases/issue_invoice.ts, composition.ts, api/events.generated.ts
invariants: only api exports contracts, use-cases receive injected ports, ids come from IdGen, time comes from Clock, events carry construction-sealed policy, unknown ids fail loud
generated: api/events.generated.ts
---

# billing

Tokens name the surface; the manifest is the first file an agent reads. Keep it flat and boring so a machine can parse it without a YAML dependency.
