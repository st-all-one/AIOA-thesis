<?php
declare(strict_types=1);

namespace Billing\Adapters;

use Billing\Api\Clock;

function fixedClock(string $at = '2026-01-02T03:04:05Z'): Clock
{
    return new class($at) implements Clock {
        public function __construct(private readonly string $at)
        {
        }

        public function now(): string
        {
            return $this->at;
        }
    };
}
