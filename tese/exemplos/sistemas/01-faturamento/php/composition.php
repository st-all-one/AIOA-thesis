<?php

declare(strict_types=1);

function run(string $operation): array {
    $adapter = new Adapter();
    [$invoice, $event] = issue_invoice($adapter);

    switch ($operation) {
        case 'issue_invoice':
            break;
        case 'add_discount':
            [$invoice, $event, $error] = add_discount($invoice, 10);
            if ($error !== null) return ['error' => $error];
            break;
        case 'cancel_invoice':
            [$discounted, , $error] = add_discount($invoice, 10);
            if ($error !== null) return ['error' => $error];
            [$invoice, $event, $error] = cancel_invoice($adapter, $discounted);
            if ($error !== null) return ['error' => $error];
            break;
        default:
            return ['error' => unmatched($operation)];
    }
    return ['snapshot' => snapshot($invoice, $event, $operation)];
}

function render(array $outcome): string {
    return isset($outcome['error']) ? errorJson($outcome['error']) : $outcome['snapshot'];
}
