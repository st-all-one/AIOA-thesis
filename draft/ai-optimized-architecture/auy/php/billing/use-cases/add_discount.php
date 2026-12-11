<?php
declare(strict_types=1);

namespace Billing\UseCases;

use Billing\Api\AppError;
use Billing\Api\Clock;
use Billing\Api\EventBus;
use Billing\Api\InvoiceDoc;
use Billing\Api\Invoicing;
use Billing\Api\Telemetry;
use function Billing\Api\discounted;
use function Billing\Api\doc;
use function Billing\Api\error;
use function Billing\Api\event;

// Mesmo par span/logEvent do CLI: "billing.add_discount" nas duas superfícies.
/** @param array<string,mixed> $input */
function add_discount(
    Invoicing $invoices,
    Clock $clock,
    EventBus $events,
    Telemetry $telemetry,
    array $input,
): InvoiceDoc|AppError {
    $name = 'billing.add_discount';

    return $telemetry->span($name, static function () use ($invoices, $clock, $events, $telemetry, $input, $name): InvoiceDoc|AppError {
        $id = $input['id'] ?? null;
        $percent = $input['percent'] ?? null;
        if (!is_string($id) || $id === '' || !is_int($percent) || $percent < 0 || $percent > 100) {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_INVALID']);
            return error(
                'E_INVALID',
                'add_discount requires id:string and percent:int in 0..100',
                ['op' => 'add_discount', 'input' => $input],
                'ex: {"id":"INV-0001","percent":10}',
            );
        }

        $current = $invoices->load($id);
        if ($current === null) {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_NOT_FOUND']);
            return error('E_NOT_FOUND', "invoice '{$id}' not found", ['op' => 'add_discount', 'id' => $id]);
        }
        if ($current->status !== 'issued') {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_CONFLICT']);
            return error('E_CONFLICT', "invoice '{$id}' is '{$current->status}'", ['op' => 'add_discount', 'id' => $id]);
        }

        $total = intdiv($current->totalMinor * (100 - $percent), 100);
        $next = discounted($current, $total);
        $invoices->store($next);
        $event = event(
            'DiscountAdded',
            $id,
            $clock->now(),
            ['percent' => $percent, 'totalMinor' => $total],
            'cli:repo',
            'redacted:v1',
        );
        $events->publish($event);
        $telemetry->logEvent($name, ['status' => 'ok', 'id' => $id, 'totalMinor' => $total]);

        return doc($next, $event);
    });
}
