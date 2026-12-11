<?php

declare(strict_types=1);

final class Line {
    public function __construct(
        public string $sku,
        public int $qty,
        public int $unitMinor,
    ) {}
}

final class Invoice {
    public function __construct(
        public string $id,
        public array $lines,
        public int $subtotalMinor,
        public int $discountPercent,
        public int $totalMinor,
        public string $status,
    ) {}
}

final class Event {
    public function __construct(
        public string $name,
        public string $schema,
        public array $listeners,
        public int $order,
    ) {}
}

final class Semantic {
    public function __construct(
        public string $id,
        public string $name,
        public string $nature,
        public string $value,
        public string $lang,
        public string $status,
        public string $alternative,
    ) {}
}

final class StructuredError extends Exception {
    public function __construct(
        public string $errorCode,
        string $message,
        public string $reproduce,
        public string $hint,
        public bool $retryable,
    ) { parent::__construct($message); }
}

const FIXED_ID = 'INV-0001';
const FIXED_CLOCK = '2026-01-01T00:00:00Z';
const OPERATIONS = ['issue_invoice', 'add_discount', 'cancel_invoice'];
