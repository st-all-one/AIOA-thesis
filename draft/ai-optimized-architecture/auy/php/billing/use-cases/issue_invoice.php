<?php
declare(strict_types=1);

namespace Billing\UseCases;

use Billing\Api\AppError;
use Billing\Api\Clock;
use Billing\Api\DomainEvent;
use Billing\Api\EventBus;
use Billing\Api\IdGen;
use Billing\Api\InvoiceDoc;
use Billing\Api\Invoicing;
use Billing\Api\Telemetry;
use function Billing\Api\doc;
use function Billing\Api\error;
use function Billing\Api\event;
use function Billing\Api\invoice;
use function Billing\Api\line;

// Portas entram, valores saem. Sem `new`, sem relógio/id próprios.
/** @param array<string,mixed> $input */
function issue_invoice(
    Invoicing $invoices,
    Clock $clock,
    IdGen $ids,
    EventBus $events,
    Telemetry $telemetry,
    array $input,
): InvoiceDoc|AppError {
    $name = 'billing.issue_invoice';

    return $telemetry->span($name, static function () use ($invoices, $clock, $ids, $events, $telemetry, $input, $name): InvoiceDoc|AppError {
        $sku = $input['sku'] ?? null;
        $amount = $input['amountMinor'] ?? null;
        if (!is_string($sku) || $sku === '' || !is_int($amount) || $amount < 0) {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_INVALID']);
            return error(
                'E_INVALID',
                'issue_invoice requires sku:string and amountMinor:int>=0',
                ['op' => 'issue_invoice', 'input' => $input],
                'ex: {"sku":"A","amountMinor":1000}',
            );
        }

        $id = $ids->next();
        $aggregate = invoice($id, [line($sku, $amount)], $amount, 'issued');
        $invoices->store($aggregate);

        $event = event(
            'InvoiceIssued',
            $id,
            $clock->now(),
            ['sku' => $sku, 'totalMinor' => $amount],
            'cli:repo',
            'redacted:v1',
        );
        $events->publish($event);
        $telemetry->logEvent($name, ['status' => 'ok', 'id' => $id]);

        return doc($aggregate, $event);
    });
}
