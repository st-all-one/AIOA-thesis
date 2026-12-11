<?php
declare(strict_types=1);

namespace Billing\Adapters;

use Billing\Api\IdGen;

function sequentialIdGen(string $prefix = 'INV', int $start = 1): IdGen
{
    return new class($prefix, $start) implements IdGen {
        public function __construct(
            private readonly string $prefix,
            private int $sequence,
        ) {
        }

        public function next(): string
        {
            return sprintf('%s-%04d', $this->prefix, $this->sequence++);
        }
    };
}
