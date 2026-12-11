---
id: payments
token: payments
public.contracts: api/contracts.ts, api/registry.ts
public.events: InvoiceIssued
commands.test: repo test module=payments
commands.verify: repo verify module=payments
commands.context: repo ctx module=payments
read_first: api/contracts.ts, use-cases/on_invoice_issued.ts, composition.ts, api/registry.ts
invariants: listens only to InvoiceIssued, imports only billing/api, received holds invoiceId and at, no billing implementation import, no raw e-mail stored
generated:
---

# payments

A listener-only module: it reacts to a public event and exposes `received()`. It never reaches into billing internals.
