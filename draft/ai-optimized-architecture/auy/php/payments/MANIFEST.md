---
id: payments
token: payments
public.contracts: Payments,Received,InvoiceIssuedListener
public.events: InvoiceReceived
commands.test: php bin/repo --json test module=payments
commands.verify: php bin/repo --json verify module=payments
commands.context: php bin/repo --json ctx module=payments
read_first: api/Payments.php,api/Received.php,api/InvoiceIssuedListener.php,listeners/on_invoice_issued.php,use-cases/record_received.php,adapters/InMemoryPayments.php,MODULE.md
invariants: listens-only,billing-api-only,no-pii,event-order
---

# payments

Escuta `InvoiceIssued` pelo `EventBus`; não conhece implementações de billing.
