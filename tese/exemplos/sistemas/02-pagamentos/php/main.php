<?php
declare(strict_types=1);

require_once __DIR__ . '/composition.php';

$args = array_slice($argv, 1);
$command = $args[0] ?? '';
$runtime = new Runtime();
$invoice = new InvoiceIssued('INV-0001', 22500);

function envelope(string $command, array $data, ?array $error, bool $success): string
{
    return json_encode(
        ['success' => $success, 'command' => $command, 'data' => $data, 'error' => $error, 'warnings' => []],
        JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES,
    );
}

function emit(string $value): int
{
    fwrite(STDOUT, $value . "\n");
    return 0;
}

switch ($command) {
    case 'run':
        $verb = $args[1] ?? '';
        if ($verb === 'replay') {
            for ($i = 0; $i < 3; $i++) {
                $runtime->dispatch(SCHEMA, EVENT_NAME, OPERATION, $invoice);
            }
        }
        $schema = $verb === 'unmatched' ? 'event/unknown' : SCHEMA;
        $value = $runtime->dispatch($schema, EVENT_NAME, OPERATION, $invoice);
        if (is_app_error($value)) {
            exit(emit(envelope('run', [], $value->toArray(), false)));
        }
        $data = ['semantic' => semantic_array($value)];
        if ($verb === 'replay') {
            $data['receipt_count'] = $runtime->receipts->count();
        }
        exit(emit(envelope('run', $data, null, true)));
    case 'golden':
        $hasher = new Sha256();
        $eventId = $hasher->digest(CANONICAL_INVOICE);
        exit(emit(envelope('golden', [
            'input' => [
                'schema' => SCHEMA,
                'operation' => ['id' => OPERATION],
                'event' => EVENT_NAME,
                'emitter' => 'faturamento',
                'invoice_id' => 'INV-0001',
                'amountMinor' => 22500,
                'event_id' => $eventId,
            ],
            'receipt' => [
                'id' => 'REC-0001',
                'event_id' => $eventId,
                'invoice_id' => 'INV-0001',
                'amountMinor' => 22500,
            ],
            'actor_hash' => '94bcaaa4',
        ], null, true)));
    default:
        fwrite(STDERR, "pagamentos: unsupported command: $command\n");
        exit(2);
}
