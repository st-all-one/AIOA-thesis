<?php
declare(strict_types=1);

require_once __DIR__ . '/adapter.php';
require_once __DIR__ . '/record_received.php';

final class Runtime
{
    public readonly EventBus $bus;
    public readonly MemoryReceipts $receipts;
    private readonly Ports $ports;

    public function __construct()
    {
        $this->bus = new EventBus();
        $this->receipts = new MemoryReceipts();
        $this->ports = new Ports(
            new DeclaredListener(),
            $this->receipts,
            new FixedClock(),
            new FixedIds(),
            new Sha256(),
        );
        $ports = $this->ports;
        $this->bus->subscribe(static function (InvoiceIssued $invoice) use ($ports): void {
            record_received(SCHEMA, EVENT_NAME, OPERATION, $invoice, $ports);
        });
    }

    public function dispatch(string $schema, string $event, string $operation, InvoiceIssued $invoice): object
    {
        return record_received($schema, $event, $operation, $invoice, $this->ports);
    }
}
