<?php
declare(strict_types=1);

namespace Billing\Adapters;

use Billing\Api\Telemetry;

/** Telemetria de teste: grava os nomes para provar que span/logEvent casam. */
function recordingTelemetry(): Telemetry
{
    return new class implements Telemetry {
        /** @var list<string> */
        private array $spans = [];

        /** @var list<array<string,mixed>> */
        private array $logs = [];

        public function span(string $name, callable $work): mixed
        {
            $this->spans[] = $name;

            return $work();
        }

        /** @param array<string,mixed> $fields */
        public function logEvent(string $name, array $fields): void
        {
            $this->logs[] = ['name' => $name] + $fields;
        }

        /** @return list<string> */
        public function spans(): array
        {
            return $this->spans;
        }

        /** @return list<array<string,mixed>> */
        public function logEvents(): array
        {
            return $this->logs;
        }
    };
}

/** Produção: logs estruturados apenas em stderr; stdout é só envelope. */
function nullTelemetry(): Telemetry
{
    return new class implements Telemetry {
        public function span(string $name, callable $work): mixed
        {
            return $work();
        }

        /** @param array<string,mixed> $fields */
        public function logEvent(string $name, array $fields): void
        {
            fwrite(STDERR, json_encode(
                ['level' => 'info', 'name' => $name] + $fields,
                JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE,
            ) . "\n");
        }

        /** @return list<string> */
        public function spans(): array
        {
            return [];
        }

        /** @return list<array<string,mixed>> */
        public function logEvents(): array
        {
            return [];
        }
    };
}
