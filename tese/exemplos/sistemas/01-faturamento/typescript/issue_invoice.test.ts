
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Adapter } from './adapter.ts';
import { issue_invoice, isIssued } from './issue_invoice.ts';
import { semantic } from './projection.ts';
import { run } from './composition.ts';

export function test(): void {
  const adapter = new Adapter();
  const result = issue_invoice(adapter);
  assert.ok(isIssued(result));
  const [invoice, event] = result;
  assert.equal(invoice.id, 'INV-0001');
  assert.equal(invoice.subtotalMinor, 25000);
  assert.equal(invoice.totalMinor, 25000);
  assert.equal(event.name, 'InvoiceIssued');
  assert.equal(event.schema, 'event/1');
  assert.deepEqual(event.listeners, ['payments.record_received']);
  assert.equal(event.order, 1);
  assert.equal(adapter.clock, '2026-01-01T00:00:00Z');

  const s = semantic(invoice);
  assert.equal(s.value, 'R$ 250,00');
  assert.equal(s.alternative, 'duas linhas; total 250 reais');

  const outcome = run('issue_invoice');
  assert.equal('snapshot' in outcome, true);
  if ('snapshot' in outcome) {
    assert.equal(outcome.snapshot, readFileSync('golden/issue_invoice.json', 'utf8'));
  }
}
