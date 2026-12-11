<?php
declare(strict_types=1);

namespace Payments\Tests;

use Billing\Api\EventBus;
use function Billing\Api\event;
use function Payments\root;

require_once dirname(__DIR__, 2) . '/tools/autoload.php';

/** @return array{module:string,assertions:int,passed:int,failed:int,details:list<string>} */
function run(): array
{
    $details = [];
    $passed = 0;
    $failed = 0;
    $check = static function (string $name, bool $ok) use (&$passed, &$failed, &$details): void {
        if ($ok) {
            $passed++;
        } else {
            $failed++;
            $details[] = $name;
        }
    };

    // Bus local implementa só o contrato de billing — nenhuma implementação cruza.
    $bus = new class implements EventBus {
        /** @var list<\Billing\Api\DomainEvent> */
        private array $events = [];

        /** @var array<string,list<callable(\Billing\Api\DomainEvent):void>> */
        private array $handlers = [];

        public function subscribe(string $name, callable $handler): void
        {
            $this->handlers[$name][] = $handler;
        }

        public function publish(\Billing\Api\DomainEvent $event): void
        {
            $this->events[] = $event;
            foreach ($this->handlers[$event->name] ?? [] as $handler) {
                $handler($event);
            }
        }

        /** @return list<\Billing\Api\DomainEvent> */
        public function events(): array
        {
            return $this->events;
        }
    };
    $payments = root($bus);
    $issued = event('InvoiceIssued', 'INV-0001', '2026-01-02T03:04:05Z', [], 'cli:repo', 'redacted:v1');
    $bus->publish($issued);

    $received = $payments->received();
    $check('one receipt', count($received) === 1);
    $check('receipt shape', $received[0]->toArray() === ['invoiceId' => 'INV-0001', 'at' => '2026-01-02T03:04:05Z']);

    $bus->publish(event('DiscountAdded', 'INV-0001', '2026-01-02T03:04:05Z', [], 'cli:repo', 'redacted:v1'));
    $check('only InvoiceIssued is consumed', count($payments->received()) === 1);
    $check('no PII in receipts', !str_contains(json_encode($payments->received(), JSON_THROW_ON_ERROR), 'cli:repo'));
    $check('payments exposes its own contract', $payments instanceof \Payments\Api\Payments);

    return [
        'module' => 'payments',
        'assertions' => $passed + $failed,
        'passed' => $passed,
        'failed' => $failed,
        'details' => $details,
    ];
}
