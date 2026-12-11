<?php

declare(strict_types=1);

function test_add_discount(): void {
    $adapter = new Adapter();
    [$invoice] = issue_invoice($adapter);
    [$next, $event, $error] = add_discount($invoice, 10);
    check($error === null, 'discount must succeed');
    equal(22500, $next->totalMinor, 'total');
    equal(10, $next->discountPercent, 'percent');
    equal('discounted', $next->status, 'status');
    equal(0, $event->order, 'no event');
    equal('R$ 225,00', semantic($next)->value, 'value');
    [, , $bad] = add_discount($invoice, 101);
    check($bad !== null, 'out of range must fail');
    equal(file_get_contents('golden/add_discount.json'), render(run('add_discount')), 'golden');
}
