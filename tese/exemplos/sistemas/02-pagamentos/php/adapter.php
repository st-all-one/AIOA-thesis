<?php
declare(strict_types=1);

require_once __DIR__ . '/contract.php';

final class MemoryReceipts implements Receipts
{
    private array $rows = [];

    public function save(Receipt $receipt): bool
    {
        foreach ($this->rows as $row) {
            if ($row->eventId === $receipt->eventId) {
                return false;
            }
        }
        $this->rows[] = $receipt;
        return true;
    }

    public function count(): int
    {
        return count($this->rows);
    }

    public function first(): ?Receipt
    {
        return $this->rows[0] ?? null;
    }
}

final class DeclaredListener implements Listener
{
    public function accept(string $schema, string $event, string $operation): bool
    {
        return $schema === SCHEMA && $event === EVENT_NAME && $operation === OPERATION;
    }
}

final class FixedClock implements Clock
{
    public function now(): string
    {
        return '2026-01-02T03:04:05Z';
    }
}

final class FixedIds implements IdGen
{
    public function next(): string
    {
        return 'REC-0001';
    }
}

final class Sha256 implements Hasher
{
    public function digest(string $canonical): string
    {
        return hash('sha256', $canonical);
    }
}

final class EventBus
{
    private array $handlers = [];

    public function subscribe(callable $handler): void
    {
        $this->handlers[] = $handler;
    }

    public function publish(InvoiceIssued $invoice): void
    {
        foreach ($this->handlers as $handler) {
            $handler($invoice);
        }
    }
}
