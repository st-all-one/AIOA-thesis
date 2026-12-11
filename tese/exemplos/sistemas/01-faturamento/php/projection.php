<?php

declare(strict_types=1);

function unmatched(string $operation): StructuredError {
    return new StructuredError(
        'unmatched.operation',
        'Operação desconhecida.',
        'repo run <verb> --json',
        'Operações válidas: issue_invoice, add_discount, cancel_invoice',
        false,
    );
}

function semantic(Invoice $invoice): Semantic {
    $reais = intdiv($invoice->totalMinor, 100);
    $cents = $invoice->totalMinor % 100;
    $discount = $invoice->discountPercent > 0
        ? ', desconto de ' . $invoice->discountPercent . ' por cento' : '';
    return new Semantic(
        'billing.invoice',
        'Nota fiscal ' . $invoice->id,
        'money',
        sprintf('R$ %d,%02d', $reais, $cents),
        'pt-BR',
        'saved',
        'duas linhas' . $discount . '; total ' . $reais . ' reais',
    );
}

function projection(Invoice $invoice): string {
    $s = semantic($invoice);
    $count = match ($invoice->status) {
        'issued' => 1,
        'discounted' => 2,
        default => 3,
    };
    $trace = [];
    foreach (array_slice(OPERATIONS, 0, $count) as $op) $trace[] = jstr($op);
    $skus = [];
    foreach ($invoice->lines as $line) $skus[] = jstr($line->sku);
    return jpretty(jobject([
        'semantic' => jobject([
            'id' => jstr($s->id), 'name' => jstr($s->name),
            'nature' => jstr($s->nature), 'value' => jstr($s->value),
            'lang' => jstr($s->lang), 'status' => jstr($s->status),
            'alternative' => jstr($s->alternative),
        ], 4),
        'json' => jobject([
            'id' => jstr($s->id), 'sku' => jarray($skus, 4),
            'totalMinor' => (string)$invoice->totalMinor, 'status' => jstr($s->status),
        ], 4),
        'summary' => jstr($s->name . ' — ' . $s->value . ' — salva.'),
        'trace' => jarray($trace, 4),
    ], 2));
}

function snapshot(Invoice $invoice, Event $event, string $operation): string {
    $lines = [];
    foreach ($invoice->lines as $line) {
        $lines[] = jobject([
            'sku' => jstr($line->sku), 'qty' => (string)$line->qty,
            'unitMinor' => (string)$line->unitMinor,
        ], 6);
    }
    $listeners = [];
    foreach ($event->listeners as $listener) $listeners[] = jstr($listener);
    return jpretty(jobject([
        'operation' => jstr($operation),
        'invoice' => jobject([
            'id' => jstr($invoice->id), 'lines' => jarray($lines, 4),
            'subtotalMinor' => (string)$invoice->subtotalMinor,
            'discountPercent' => (string)$invoice->discountPercent,
            'totalMinor' => (string)$invoice->totalMinor,
            'status' => jstr($invoice->status),
        ], 2),
        'event' => jobject([
            'name' => jopt($event->name), 'schema' => jopt($event->schema),
            'listeners' => jarray($listeners, 4), 'order' => (string)$event->order,
        ], 2),
        'projections' => rtrim(projection($invoice), "\n"),
    ], 0));
}

function errorJson(StructuredError $e): string {
    return jpretty(jobject([
        'code' => jstr($e->errorCode), 'message' => jstr($e->getMessage()),
        'reproduce' => jstr($e->reproduce), 'hint' => jstr($e->hint),
        'retryable' => $e->retryable ? 'true' : 'false',
    ], 0));
}
