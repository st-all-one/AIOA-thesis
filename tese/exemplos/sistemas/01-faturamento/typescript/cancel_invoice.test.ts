
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Adapter } from './adapter.ts';
import { issue_invoice, isIssued } from './issue_invoice.ts';
import { add_discount, isDiscounted } from './add_discount.ts';
import { cancel_invoice, isCancelled } from './cancel_invoice.ts';
import { semantic } from './projection.ts';
import { run } from './composition.ts';

export function test(): void {
  const adapter = new Adapter();
  const issued = issue_invoice(adapter);
  assert.ok(isIssued(issued));
  const discounted = add_discount(issued[0], 10);
  assert.ok(isDiscounted(discounted));
  const result = cancel_invoice(adapter, discounted[0]);
  assert.ok(isCancelled(result));
  assert.equal(result[0].status, 'cancelled');
  assert.equal(result[0].totalMinor, 22500);
  assert.equal(result[1].name, 'InvoiceCancelled');
  assert.equal(result[1].schema, 'event/1');
  assert.equal(result[1].order, 2);
  assert.equal(semantic(result[0]).status, 'saved');
  assert.ok(!isCancelled(cancel_invoice(adapter, result[0])));

  const outcome = run('cancel_invoice');
  assert.equal('snapshot' in outcome, true);
  if ('snapshot' in outcome) {
    assert.equal(outcome.snapshot, readFileSync('golden/cancel_invoice.json', 'utf8'));
  }
}
