<?php
declare(strict_types=1);

namespace Payments\Api;

final readonly class Received
{
    public function __construct(
        public string $invoiceId,
        public string $at,
    ) {
    }

    /** @return array<string,string> */
    public function toArray(): array
    {
        return ['invoiceId' => $this->invoiceId, 'at' => $this->at];
    }
}
