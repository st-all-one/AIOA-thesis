<?php

declare(strict_types=1);

function cancel_invoice(Adapter $adapter, Invoice $invoice): array {
    if ($invoice->status === 'cancelled') {
        return [null, null, new StructuredError(
            'invoice.conflict', 'Nota já cancelada.',
            'repo run cancel_invoice --json', 'Cancele uma nota emitida ou com desconto', false,
        )];
    }
    $next = new Invoice(
        $invoice->id, $invoice->lines, $invoice->subtotalMinor,
        $invoice->discountPercent, $invoice->totalMinor, 'cancelled',
    );
    $event = new Event('InvoiceCancelled', 'event/1', [], 2);
    $adapter->publish($event);
    return [$next, $event, null];
}
