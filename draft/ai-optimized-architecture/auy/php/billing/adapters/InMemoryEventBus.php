<?php
declare(strict_types=1);

namespace Billing\Adapters;

use Billing\Api\DomainEvent;
use Billing\Api\EventBus;

function inMemoryEventBus(): EventBus
{
    return new class implements EventBus {
        /** @var array<string,list<callable(DomainEvent):void>> */
        private array $handlers = [];

        /** @var list<DomainEvent> */
        private array $events = [];

        public function subscribe(string $name, callable $handler): void
        {
            $this->handlers[$name][] = $handler;
        }

        public function publish(DomainEvent $event): void
        {
            $this->events[] = $event;
            foreach ($this->handlers[$event->name] ?? [] as $handler) {
                $handler($event);
            }
        }

        /** @return list<DomainEvent> */
        public function events(): array
        {
            return $this->events;
        }
    };
}
