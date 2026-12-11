<?php
declare(strict_types=1);

namespace Payments\Api;

// Superfície única do módulo: ninguém importa adaptadores de payments.
interface Payments
{
    public function record(string $invoiceId, string $at): void;

    /** @return list<Received> */
    public function received(): array;
}
