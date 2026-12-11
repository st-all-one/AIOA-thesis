<?php
declare(strict_types=1);

namespace Billing\Api;

// Único canal entre módulos: payments assina, billing publica.
interface EventBus
{
    public function subscribe(string $name, callable $handler): void;

    public function publish(DomainEvent $event): void;

    /** @return list<DomainEvent> */
    public function events(): array;
}
