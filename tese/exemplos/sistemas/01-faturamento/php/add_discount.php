<?php

declare(strict_types=1);

function add_discount(Invoice $invoice, int $percent): array {
    if ($percent < 0 || $percent > 100) {
        return [null, null, new StructuredError(
            'invalid.discount', 'Desconto fora do intervalo.',
            'repo run add_discount --json', 'Informe um percentual entre 0 e 100', false,
        )];
    }
    $next = new Invoice(
        $invoice->id, $invoice->lines, $invoice->subtotalMinor,
        $percent, intdiv($invoice->subtotalMinor * (100 - $percent), 100), 'discounted',
    );
    return [$next, new Event('', '', [], 0), null];
}
