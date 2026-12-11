<?php
declare(strict_types=1);

namespace Billing\Adapters;

use Billing\Api\Invoice;
use Billing\Api\Invoices;

// Adaptadores são anônimos: nenhuma classe pública fora de `Api`.
function inMemoryInvoices(): Invoices
{
    return new class implements Invoices {
        /** @var array<string,Invoice> */
        private array $rows = [];

        public function table(): string
        {
            return 'billing.invoices';
        }

        public function load(string $id): ?Invoice
        {
            return $this->rows[$id] ?? null;
        }

        public function store(Invoice $invoice): void
        {
            $this->rows[$invoice->id] = $invoice;
        }

        /** @return list<Invoice> */
        public function all(): array
        {
            $rows = $this->rows;
            ksort($rows);

            return array_values($rows);
        }
    };
}
