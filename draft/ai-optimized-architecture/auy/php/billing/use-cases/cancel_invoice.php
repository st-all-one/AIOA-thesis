<?php
declare(strict_types=1);

namespace Billing\UseCases;

use Billing\Api\AppError;
use Billing\Api\Clock;
use Billing\Api\EventBus;
use Billing\Api\InvoiceDoc;
use Billing\Api\Invoicing;
use Billing\Api\Telemetry;
use function Billing\Api\cancelled;
use function Billing\Api\doc;
use function Billing\Api\error;
use function Billing\Api\event;

// Conflito é valor estruturado; o chamador decide o exit code.
/** @param array<string,mixed> $input */
function cancel_invoice(
    Invoicing $invoices,
    Clock $clock,
    EventBus $events,
    Telemetry $telemetry,
    array $input,
): InvoiceDoc|AppError {
    $name = 'billing.cancel_invoice';

    return $telemetry->span($name, static function () use ($invoices, $clock, $events, $telemetry, $input, $name): InvoiceDoc|AppError {
        $id = $input['id'] ?? null;
        if (!is_string($id) || $id === '') {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_INVALID']);
            return error(
                'E_INVALID',
                'cancel_invoice requires id:string',
                ['op' => 'cancel_invoice', 'input' => $input],
                'ex: {"id":"INV-0001"}',
            );
        }

        $current = $invoices->load($id);
        if ($current === null) {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_NOT_FOUND']);
            return error('E_NOT_FOUND', "invoice '{$id}' not found", ['op' => 'cancel_invoice', 'id' => $id]);
        }
        if ($current->status === 'cancelled') {
            $telemetry->logEvent($name, ['status' => 'error', 'code' => 'E_CONFLICT']);
            return error('E_CONFLICT', "invoice '{$id}' is already cancelled", ['op' => 'cancel_invoice', 'id' => $id]);
        }

        $next = cancelled($current);
        $invoices->store($next);
        $event = event(
            'InvoiceCancelled',
            $id,
            $clock->now(),
            ['from' => $current->status],
            'cli:repo',
            'redacted:v1',
        );
        $events->publish($event);
        $telemetry->logEvent($name, ['status' => 'ok', 'id' => $id]);

        return doc($next, $event);
    });
}
