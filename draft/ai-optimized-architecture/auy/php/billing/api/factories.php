<?php
declare(strict_types=1);

namespace Billing\Api;

// Fábricas puras de valores: os casos de uso não chamam `new`, não resolvem
// dependências e não conhecem adaptadores — só recebem portas.
function line(string $sku, int $amountMinor): Line
{
    return new Line('line', $sku, $sku, $amountMinor);
}

/** @param list<Line> $lines */
function invoice(string $id, array $lines, int $totalMinor, string $status): Invoice
{
    return new Invoice($id, Invoice::numberFromId($id), $lines, $totalMinor, $status);
}

function discounted(Invoice $invoice, int $totalMinor): Invoice
{
    return new Invoice($invoice->id, $invoice->number, $invoice->lines, $totalMinor, $invoice->status);
}

function cancelled(Invoice $invoice): Invoice
{
    return new Invoice($invoice->id, $invoice->number, $invoice->lines, $invoice->totalMinor, 'cancelled');
}

/** @param array<string,mixed> $payload */
function event(string $name, string $invoiceId, string $at, array $payload, string $actor, string $policy): DomainEvent
{
    return new DomainEvent($name, $invoiceId, $at, $payload, hash('sha256', $actor), $policy);
}

function doc(Invoice $invoice, DomainEvent $event): InvoiceDoc
{
    return InvoiceDoc::build($invoice, $event);
}

/** @param array<string,mixed> $reproduce */
function error(string $code, string $message, array $reproduce, ?string $hint = null, bool $retryable = false): AppError
{
    return new AppError($code, $message, $reproduce, $hint, $retryable);
}
