
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Adapter } from './adapter.ts';
import { issue_invoice, isIssued } from './issue_invoice.ts';
import { add_discount, isDiscounted } from './add_discount.ts';
import { semantic } from './projection.ts';
import { run } from './composition.ts';

export function test(): void {
  const adapter = new Adapter();
  const issued = issue_invoice(adapter);
  assert.ok(isIssued(issued));
  const result = add_discount(issued[0], 10);
  assert.ok(isDiscounted(result));
  assert.equal(result[0].totalMinor, 22500);
  assert.equal(result[0].discountPercent, 10);
  assert.equal(result[0].status, 'discounted');
  assert.equal(result[1].order, 0);
  assert.equal(semantic(result[0]).value, 'R$ 225,00');
  assert.ok(!isDiscounted(add_discount(issued[0], 101)));

  const outcome = run('add_discount');
  assert.equal('snapshot' in outcome, true);
  if ('snapshot' in outcome) {
    assert.equal(outcome.snapshot, readFileSync('golden/add_discount.json', 'utf8'));
  }
}
