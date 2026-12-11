<?php
declare(strict_types=1);


const SCHEMA = 'event/1';
const EVENT_NAME = 'InvoiceIssued';
const OPERATION = 'record_received';
const ERROR_CODE = 'unmatched.error';

final class InvoiceIssued
{
    public function __construct(
        public readonly string $invoiceId,
        public readonly int $amountMinor,
    ) {}
}

final class Semantic
{
    public function __construct(
        public readonly string $id,
        public readonly string $name,
        public readonly string $nature,
        public readonly string $value,
        public readonly string $lang,
        public readonly string $status,
        public readonly string $alternative,
    ) {}
}

final class Receipt
{
    public function __construct(
        public readonly string $id,
        public readonly string $eventId,
        public readonly string $invoiceId,
        public readonly int $amountMinor,
    ) {}
}

interface Receipts
{
    public function save(Receipt $receipt): bool;
    public function count(): int;
    public function first(): ?Receipt;
}

interface Clock
{
    public function now(): string;
}

interface IdGen
{
    public function next(): string;
}

interface Listener
{
    public function accept(string $schema, string $event, string $operation): bool;
}

interface Hasher
{
    public function digest(string $canonical): string;
}

final class AppError
{
    public function __construct(
        public readonly string $code,
        public readonly string $message,
        public readonly string $reproduce,
        public readonly string $hint,
        public readonly bool $retryable,
    ) {}

    public function toArray(): array
    {
        return [
            'code' => $this->code,
            'message' => $this->message,
            'reproduce' => $this->reproduce,
            'hint' => $this->hint,
            'retryable' => $this->retryable,
        ];
    }
}

function unmatched(): AppError
{
    return new AppError(
        ERROR_CODE,
        'Evento sem correspondência.',
        'pagamentos run record_received --json',
        'Opções: schema event/1, evento InvoiceIssued, listener record_received',
        false,
    );
}

function semantic_of(InvoiceIssued $invoice): Semantic
{
    $reais = intdiv($invoice->amountMinor, 100);
    $cents = $invoice->amountMinor % 100;
    return new Semantic(
        'payments.receipt',
        'Recebimento REC-0001',
        'money',
        sprintf('R$ %d,%02d', $reais, $cents),
        'pt-BR',
        'saved',
        'recebimento da nota ' . $invoice->invoiceId . ', sem dados de pagador',
    );
}

function semantic_array(Semantic $value): array
{
    return [
        'id' => $value->id,
        'name' => $value->name,
        'nature' => $value->nature,
        'value' => $value->value,
        'lang' => $value->lang,
        'status' => $value->status,
        'alternative' => $value->alternative,
    ];
}
