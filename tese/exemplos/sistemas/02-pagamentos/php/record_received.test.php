<?php
declare(strict_types=1);

require_once __DIR__ . '/composition.php';

final class ClosedListener implements Listener
{
    public function accept(string $schema, string $event, string $operation): bool
    {
        return false;
    }
}

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FALHA: $message\n");
        exit(1);
    }
}

function test_ports(): Ports
{
    return new Ports(
        new DeclaredListener(),
        new MemoryReceipts(),
        new FixedClock(),
        new FixedIds(),
        new Sha256(),
    );
}

$invoice = new InvoiceIssued('INV-0001', 22500);

$ports = test_ports();
$value = record_received(SCHEMA, EVENT_NAME, OPERATION, $invoice, $ports);
check($value instanceof Semantic && $value->name === 'Recebimento REC-0001', 'projeção');
check($value instanceof Semantic && $value->value === 'R$ 225,00', 'valor');
check($ports->receipts->count() === 1, 'um recibo');

$ports = test_ports();
record_received(SCHEMA, EVENT_NAME, OPERATION, $invoice, $ports);
record_received(SCHEMA, EVENT_NAME, OPERATION, $invoice, $ports);
check($ports->receipts->count() === 1, 'replay sem duplicação');

$ports = test_ports();
$value = record_received('event/unknown', EVENT_NAME, OPERATION, $invoice, $ports);
check(is_app_error($value) && $value->code === ERROR_CODE, 'schema desconhecido');
check($ports->receipts->count() === 0, 'sem gravação no erro');

$ports = test_ports();
$ports = new Ports(
    new ClosedListener(),
    $ports->receipts,
    $ports->clock,
    $ports->ids,
    $ports->hasher,
);
$value = record_received(SCHEMA, EVENT_NAME, OPERATION, $invoice, $ports);
check(is_app_error($value) && $value->code === ERROR_CODE, 'listener não declarado');

$runtime = new Runtime();
$runtime->bus->publish($invoice);
$receipt = $runtime->receipts->first();
check($receipt !== null, 'evento entregue');
check(
    $receipt?->eventId === '8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571',
    'id canônico',
);

fwrite(STDOUT, "PHP: 5 testes, 9 asserções\n");
