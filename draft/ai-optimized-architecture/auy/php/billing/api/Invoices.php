<?php
declare(strict_types=1);

namespace Billing\Api;

interface Invoices extends Invoicing
{
    public function table(): string;

    /** @return list<Invoice> */
    public function all(): array;
}
