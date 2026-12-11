# billing

Owns invoice issuance, cancellation and discounts.

- `MANIFEST.md` — flat front matter: id, token, contracts, events, tables, commands, read-first list, invariants.
- `api/` — the only directory that exports symbols: ports, domain types, errors, AST, operation table, projection table, registry, generated events.
- `use-cases/` — one file per operation; each registers `{terminal, error, run}` in `api/operations.ts` and receives all ports as `OpContext`.
- `adapters/` — in-memory invoices, fixed clock, sequential ids, ordered event bus, recording telemetry. Registers providers into `api/registry.ts`; exports nothing.
- `api/contracts.ts` — `SemanticNode` (`id`, `name`, `nature`, `value`, `lang`, `status?`, `alternative?`) is the mandatory meaning contract; other projections derive from it.
- `projections.ts` — registers `json`, `summary`, `trace`, `semantic`. Unknown id → `E_UNMATCHED`.
- `composition.ts` — side-effect root: imports adapters, use cases and projections, registers the app factory.
- `tests/` — use-case, AST and CLI checks.

## Surface

`repo ctx module=billing` gives the short read-first list; `repo verify module=billing` runs all 14 gates; `repo test module=billing` runs the local tests.

## Invariants

Every meaningful AST node carries a `SemanticNode`: no separate accessibility view. Assistive technology remains necessary; universal removes unnecessary adaptation.
