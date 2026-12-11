<?php
declare(strict_types=1);

namespace Payments\Api;

use Billing\Api\DomainEvent;

interface InvoiceIssuedListener
{
    public function onInvoiceIssued(DomainEvent $event): void;
}
