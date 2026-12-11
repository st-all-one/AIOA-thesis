<?php
declare(strict_types=1);

namespace Billing\Api;

use Generator;

// AST selada: nenhum setter, nenhuma mutação após a construção.
final readonly class InvoiceDoc
{
    /** @param array<string,mixed> $node @param array<string,mixed> $trace */
    private function __construct(
        private array $node,
        private array $trace,
    ) {
    }

    /** A política entra na trilha aqui e nunca mais muda. */
    public static function build(Invoice $invoice, DomainEvent $event): self
    {
        $lines = array_map(
            static fn (Line $line): array => [
                'kind' => 'line',
                'sku' => $line->sku,
                'description' => $line->description,
                'amountMinor' => $line->amountMinor,
            ],
            $invoice->lines,
        );

        return new self(
            [
                'kind' => 'invoice',
                'number' => $invoice->number,
                'lines' => $lines,
            ],
            [
                'event' => $event->name,
                'at' => $event->at,
                'actorHash' => $event->actorHash,
                'policy' => $event->policy,
            ],
        );
    }

    /** @return array<string,mixed> */
    public function node(): array
    {
        return $this->node;
    }

    /** @return array<string,mixed> */
    public function trace(): array
    {
        return $this->trace;
    }

    /** Hash estável de documento + trilha; muda se qualquer nó mudar. */
    public function seal(): string
    {
        return hash('sha256', json_encode(
            [$this->node, $this->trace],
            JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE,
        ));
    }

    /** Percurso em ordem explícita: raiz, depois linhas. */
    /** @return Generator<int,array<string,mixed>> */
    public function walk(): Generator
    {
        $root = $this->node;
        $lines = $root['lines'];
        unset($root['lines']);
        yield $root;
        foreach ($lines as $line) {
            yield $line;
        }
    }
}
