---
id: billing
token: billing
public.contracts: Invoicing,Invoices,Clock,IdGen,EventBus,Telemetry,Invoice,Line,DomainEvent,AppError,InvoiceDoc,SemanticNode,EVENTS
public.events: InvoiceIssued,DiscountAdded,InvoiceCancelled
data.tables: billing.invoices
commands.test: php bin/repo --json test module=billing
commands.verify: php bin/repo --json verify module=billing
commands.context: php bin/repo --json ctx module=billing
read_first: api/Invoicing.php,api/Invoice.php,api/InvoiceDoc.php,use-cases/issue_invoice.php,adapters/InMemoryInvoices.php,MODULE.md,api/EVENTS.php
invariants: readonly-ast,sealed-policy,deterministic-clock,injected-ports,structured-errors
---

# billing

Faturação é o dono do agregado `Invoice`. O manifesto acima é a superfície
machine-readable: o CLI `repo` lê essas chaves, não este texto.
