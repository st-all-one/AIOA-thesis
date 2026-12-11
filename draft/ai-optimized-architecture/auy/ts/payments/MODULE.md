# payments

Reacts to `InvoiceIssued` and exposes `received(): {invoiceId, at}[]`.

- `MANIFEST.md` — flat front matter, no `data.tables`: this module owns no data model.
- `api/` — listener contract, store port and registry; imports only `billing/api`.
- `use-cases/on_invoice_issued.ts` — registers a listener that ignores every other event and stores no e-mail.
- `adapters/memory.ts` — in-memory store provider.
- `composition.ts` — side-effect root: subscribes the listener to a bus supplied by the caller.
- `tests/` — listener tests with a fake bus built from `billing/api` types only.

## Surface

`repo ctx module=payments`, `repo verify module=payments`, `repo test module=payments`.

## Invariants

No import from `billing/adapters`, `billing/use-cases` or `billing/composition`. No clock or id generation: `at` comes from the event.
