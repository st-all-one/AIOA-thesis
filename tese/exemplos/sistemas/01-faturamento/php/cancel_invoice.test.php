<?php

declare(strict_types=1);

function test_cancel_invoice(): void {
    $adapter = new Adapter();
    [$invoice] = issue_invoice($adapter);
    [$discounted] = add_discount($invoice, 10);
    [$next, $event, $error] = cancel_invoice($adapter, $discounted);
    check($error === null, 'cancel must succeed');
    equal('cancelled', $next->status, 'status');
    equal(22500, $next->totalMinor, 'total preserved');
    equal('InvoiceCancelled', $event->name, 'event');
    equal('event/1', $event->schema, 'schema');
    equal(2, $event->order, 'order');
    equal('saved', semantic($next)->status, 'semantic status');
    [, , $conflict] = cancel_invoice($adapter, $next);
    check($conflict !== null, 'double cancellation must fail');
    equal(file_get_contents('golden/cancel_invoice.json'), render(run('cancel_invoice')), 'golden');
}

function test_unmatched(): void {
    $outcome = run('no_such_operation');
    check(isset($outcome['error']), 'unmatched must yield error');
    equal('unmatched.operation', $outcome['error']->errorCode, 'code');
}
