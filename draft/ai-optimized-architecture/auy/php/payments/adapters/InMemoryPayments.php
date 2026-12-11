<?php
declare(strict_types=1);

namespace Payments\Adapters;

use Payments\Api\Payments;
use Payments\Api\Received;

function inMemoryPayments(): Payments
{
    return new class implements Payments {
        /** @var list<Received> */
        private array $received = [];

        public function record(string $invoiceId, string $at): void
        {
            $this->received[] = new Received($invoiceId, $at);
        }

        /** @return list<Received> */
        public function received(): array
        {
            return $this->received;
        }
    };
}
