<?php

declare(strict_types=1);

function issue_invoice(Adapter $adapter): array {
    $lines = [
        new Line('A', 2, 10000),
        new Line('B', 1, 5000),
    ];
    $subtotal = 0;
    foreach ($lines as $line) $subtotal += $line->qty * $line->unitMinor;
    $invoice = new Invoice($adapter->newId(), $lines, $subtotal, 0, $subtotal, 'issued');
    $event = new Event(
        'InvoiceIssued', 'event/1', ['payments.record_received'], 1
    );
    $adapter->publish($event);
    return [$invoice, $event];
}
