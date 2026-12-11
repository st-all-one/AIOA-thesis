<?php
declare(strict_types=1);

namespace Payments\UseCases;

use Billing\Api\DomainEvent;
use Payments\Api\Payments;

// Caso de uso de escuta: converte o evento em registro local, sem publicar.
function record_received(Payments $payments, DomainEvent $event): void
{
    $payments->record($event->invoiceId, $event->at);
}
