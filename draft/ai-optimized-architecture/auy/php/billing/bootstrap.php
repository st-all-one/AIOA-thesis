<?php
declare(strict_types=1);

namespace Billing;

use Billing\Api\EventBus;
use Billing\Api\Telemetry;
use function Billing\Adapters\fixedClock;
use function Billing\Adapters\inMemoryEventBus;
use function Billing\Adapters\inMemoryInvoices;
use function Billing\Adapters\nullTelemetry;
use function Billing\Adapters\sequentialIdGen;

// Root ownership: o único lugar que compõe adaptadores.
/** @return array{invoices:mixed,clock:mixed,ids:mixed,events:EventBus,telemetry:Telemetry} */
function root(?EventBus $events = null, ?Telemetry $telemetry = null): array
{
    return [
        'invoices' => inMemoryInvoices(),
        'clock' => fixedClock(),
        'ids' => sequentialIdGen(),
        'events' => $events ?? inMemoryEventBus(),
        'telemetry' => $telemetry ?? nullTelemetry(),
    ];
}
