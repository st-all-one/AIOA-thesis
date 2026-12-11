---
id: payments
token: payments
public.contracts: Payments,Receipt
public.events: InvoiceIssued
commands.test: cargo test
commands.verify: cargo run --bin repo -- --json verify module=payments
commands.context: cargo run --bin repo -- --json ctx module=payments
read_first: api/mod.rs,adapters/handler.rs,composition.rs,MODULE.md
invariants: imports billing/api only,listens to InvoiceIssued only,no billing implementation imports
---
