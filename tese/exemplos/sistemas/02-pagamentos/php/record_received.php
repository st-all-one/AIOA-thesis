<?php
declare(strict_types=1);

require_once __DIR__ . '/contract.php';

final class Ports
{
    public function __construct(
        public readonly Listener $listener,
        public readonly Receipts $receipts,
        public readonly Clock $clock,
        public readonly IdGen $ids,
        public readonly Hasher $hasher,
    ) {}
}

const CANONICAL_INVOICE = '{"amountMinor":22500,"emitter":"faturamento","event":"InvoiceIssued","invoice_id":"INV-0001","operation":{"id":"record_received"},"schema":"event/1"}';

function record_received(string $schema, string $eventName, string $operation, InvoiceIssued $invoice, Ports $ports): object
{
    $ports->clock->now();
    $ports->ids->next();
    if (
        $schema !== SCHEMA ||
        $eventName !== EVENT_NAME ||
        $operation !== OPERATION ||
        !$ports->listener->accept($schema, $eventName, $operation)
    ) {
        return unmatched();
    }
    $ports->receipts->save(new Receipt(
        'REC-0001',
        $ports->hasher->digest(CANONICAL_INVOICE),
        $invoice->invoiceId,
        $invoice->amountMinor,
    ));
    return semantic_of($invoice);
}

function is_app_error(object $value): bool
{
    return $value instanceof AppError;
}
