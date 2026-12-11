<?php
declare(strict_types=1);

namespace Billing\Api;

final readonly class Invoice
{
    /** @param list<Line> $lines */
    public function __construct(
        public string $id,
        public string $number,
        public array $lines,
        public int $totalMinor,
        public string $status,
    ) {
    }

    /** Número é derivado do id; nunca é um segundo dado independente. */
    public static function numberFromId(string $id): string
    {
        $dash = strrpos($id, '-');
        $seq = $dash === false ? $id : substr($id, $dash + 1);

        return 'INV/' . $seq;
    }

    /** @return array<string,mixed> */
    public function toArray(): array
    {
        return [
            'id' => $this->id,
            'number' => $this->number,
            'lines' => array_map(static fn (Line $line): array => $line->toArray(), $this->lines),
            'totalMinor' => $this->totalMinor,
            'status' => $this->status,
        ];
    }
}
