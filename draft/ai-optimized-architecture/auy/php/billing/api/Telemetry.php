<?php
declare(strict_types=1);

namespace Billing\Api;

// Mesmo nome em span() e logEvent(): a trilha e a métrica não divergem.
interface Telemetry
{
    /** @return mixed */
    public function span(string $name, callable $work): mixed;

    /** @param array<string,mixed> $fields */
    public function logEvent(string $name, array $fields): void;

    /** @return list<string> */
    public function spans(): array;

    /** @return list<array<string,mixed>> */
    public function logEvents(): array;
}
