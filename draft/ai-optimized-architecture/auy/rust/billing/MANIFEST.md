---
id: billing
token: billing
public.contracts: Invoicing,Invoices,Clock,IdGen,EventBus,Telemetry,Invoice,Line,DomainEvent,AppError,InvoiceDoc,EVENTS
public.events: DiscountAdded,InvoiceCancelled,InvoiceIssued
data.tables: billing.invoices
commands.test: cargo test
commands.verify: cargo run --bin repo -- --json verify module=billing
commands.context: cargo run --bin repo -- --json ctx module=billing
read_first: api/mod.rs,api/ports.rs,api/doc.rs,api/error.rs,use-cases/mod.rs,use-cases/issue_invoice.rs,MODULE.md
invariants: ids from IdGen,time from Clock,no adapters in use cases,structured errors only
---
