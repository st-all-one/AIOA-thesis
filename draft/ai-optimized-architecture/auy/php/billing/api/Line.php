<?php
declare(strict_types=1);

namespace Billing\Api;

final readonly class Line
{
    public function __construct(
        public string $kind,
        public string $sku,
        public string $description,
        public int $amountMinor,
    ) {
    }

    /** @return array<string,mixed> */
    public function toArray(): array
    {
        return [
            'kind' => $this->kind,
            'sku' => $this->sku,
            'description' => $this->description,
            'amountMinor' => $this->amountMinor,
        ];
    }
}
