<?php

declare(strict_types=1);

function test_issue_invoice(): void {
    $adapter = new Adapter();
    [$invoice, $event] = issue_invoice($adapter);
    equal('INV-0001', $invoice->id, 'id');
    equal(25000, $invoice->subtotalMinor, 'subtotal');
    equal(25000, $invoice->totalMinor, 'total');
    equal('InvoiceIssued', $event->name, 'event');
    equal('event/1', $event->schema, 'schema');
    equal(['payments.record_received'], $event->listeners, 'listeners');
    equal(1, $event->order, 'order');
    equal(FIXED_CLOCK, $adapter->clock, 'clock');
    $s = semantic($invoice);
    equal('R$ 250,00', $s->value, 'value');
    equal('duas linhas; total 250 reais', $s->alternative, 'alternative');
    equal(file_get_contents('golden/issue_invoice.json'), render(run('issue_invoice')), 'golden');
}
