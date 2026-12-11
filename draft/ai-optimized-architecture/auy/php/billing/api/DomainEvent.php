<?php
declare(strict_types=1);

namespace Billing\Api;

final readonly class DomainEvent
{
    /** @param array<string,mixed> $payload */
    public function __construct(
        public string $name,
        public string $invoiceId,
        public string $at,
        public array $payload,
        public string $actorHash,
        public string $policy,
    ) {
    }

    /** @return array<string,mixed> */
    public function toArray(): array
    {
        return [
            'name' => $this->name,
            'invoiceId' => $this->invoiceId,
            'at' => $this->at,
            'payload' => $this->payload,
            'actorHash' => $this->actorHash,
            'policy' => $this->policy,
        ];
    }
}
