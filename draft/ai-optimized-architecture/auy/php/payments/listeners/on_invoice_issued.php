<?php
declare(strict_types=1);

namespace Payments\Listeners;

use Billing\Api\DomainEvent;
use Payments\Api\Payments;
use function Payments\UseCases\record_received;

// Só contratos de billing cruzam a fronteira; nenhuma implementação.
function on_invoice_issued(Payments $payments, DomainEvent $event): void
{
    record_received($payments, $event);
}
