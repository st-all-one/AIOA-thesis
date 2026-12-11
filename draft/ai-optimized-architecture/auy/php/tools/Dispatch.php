<?php
declare(strict_types=1);

namespace Repo\Api;

use Billing\Api\AppError;
use Billing\Api\InvoiceDoc;

// Tabela, não if-chain: adicionar operação é acrescentar uma linha terminal.
/** @return array<string,array{terminal:bool,error:AppError,run:callable}> */
function operations(): array
{
    return [
        'issue_invoice' => [
            'terminal' => true,
            'error' => err(
                'E_INVALID',
                'issue_invoice expects sku:string and amountMinor:int>=0',
                ['op' => 'issue_invoice'],
                'ex: {"sku":"A","amountMinor":1000}',
            ),
            'run' => static function (array $ports, array $input): InvoiceDoc|AppError {
                return \Billing\UseCases\issue_invoice(
                    $ports['invoices'], $ports['clock'], $ports['ids'],
                    $ports['events'], $ports['telemetry'], $input,
                );
            },
        ],
        'cancel_invoice' => [
            'terminal' => true,
            'error' => err(
                'E_INVALID',
                'cancel_invoice expects id:string',
                ['op' => 'cancel_invoice'],
                'ex: {"id":"INV-0001"}',
            ),
            'run' => static function (array $ports, array $input): InvoiceDoc|AppError {
                return \Billing\UseCases\cancel_invoice(
                    $ports['invoices'], $ports['clock'], $ports['events'],
                    $ports['telemetry'], $input,
                );
            },
        ],
        'add_discount' => [
            'terminal' => true,
            'error' => err(
                'E_INVALID',
                'add_discount expects id:string and percent:int in 0..100',
                ['op' => 'add_discount'],
                'ex: {"id":"INV-0001","percent":10}',
            ),
            'run' => static function (array $ports, array $input): InvoiceDoc|AppError {
                return \Billing\UseCases\add_discount(
                    $ports['invoices'], $ports['clock'], $ports['events'],
                    $ports['telemetry'], $input,
                );
            },
        ],
    ];
}

/** @return list<string> */
function validOps(): array
{
    return array_keys(operations());
}

function dispatch(array $ports, string $op, array $input): InvoiceDoc|AppError
{
    $ops = operations();
    if (!isset($ops[$op])) {
        return err(
            'E_UNMATCHED',
            "unknown op '{$op}'",
            ['op' => $op],
            'valid: ' . implode(',', validOps()) . '; did you mean ' . suggest($op, validOps()) . '?',
        );
    }

    try {
        return ($ops[$op]['run'])($ports, $input);
    } catch (\Throwable $exception) {
        return err(
            'E_INTERNAL',
            'dispatch failed',
            ['op' => $op, 'exception' => $exception::class],
            'check the composition root, not the use case',
        );
    }
}
