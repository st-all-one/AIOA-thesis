<?php
declare(strict_types=1);

namespace Billing\Api;

// Contrato explícito: casos de uso conhecem esta porta, nunca o adaptador.
interface Invoicing
{
    public function load(string $id): ?Invoice;

    public function store(Invoice $invoice): void;
}
