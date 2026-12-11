<?php
declare(strict_types=1);

// Ordem explícita: interfaces antes das implementações, sem varredura mágica.
$root = dirname(__DIR__);
$files = [
    'billing/api/AppError.php',
    'billing/api/Line.php',
    'billing/api/Invoice.php',
    'billing/api/DomainEvent.php',
    'billing/api/Invoicing.php',
    'billing/api/Invoices.php',
    'billing/api/Clock.php',
    'billing/api/IdGen.php',
    'billing/api/EventBus.php',
    'billing/api/Telemetry.php',
    'billing/api/InvoiceDoc.php',
    'billing/api/EVENTS.php',
    'billing/api/factories.php',
    'billing/api/projections.php',
    'billing/adapters/InMemoryInvoices.php',
    'billing/adapters/FixedClock.php',
    'billing/adapters/SequentialIdGen.php',
    'billing/adapters/InMemoryEventBus.php',
    'billing/adapters/Telemetry.php',
    'billing/use-cases/issue_invoice.php',
    'billing/use-cases/cancel_invoice.php',
    'billing/use-cases/add_discount.php',
    'billing/bootstrap.php',
    'payments/api/Payments.php',
    'payments/api/Received.php',
    'payments/api/InvoiceIssuedListener.php',
    'payments/use-cases/record_received.php',
    'payments/adapters/InMemoryPayments.php',
    'payments/listeners/on_invoice_issued.php',
    'payments/bootstrap.php',
    'tools/Errors.php',
    'tools/Manifest.php',
    'tools/Generated.php',
    'tools/Dispatch.php',
    'tools/Gates.php',
    'tools/Cli.php',
];
foreach ($files as $file) {
    require_once $root . '/' . $file;
}
