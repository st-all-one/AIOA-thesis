<?php
declare(strict_types=1);

namespace Payments;

use Billing\Api\EventBus;
use Payments\Api\Payments;
use function Payments\Adapters\inMemoryPayments;
use function Payments\Listeners\on_invoice_issued;

// Único ponto de assinatura: payments escuta, nunca publica.
function root(EventBus $events): Payments
{
    $payments = inMemoryPayments();
    $events->subscribe('InvoiceIssued', static function (\Billing\Api\DomainEvent $event) use ($payments): void {
        on_invoice_issued($payments, $event);
    });

    return $payments;
}
