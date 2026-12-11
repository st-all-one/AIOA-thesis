
import { Adapter } from './adapter.ts';
import * as issue from './issue_invoice.ts';
import * as discount from './add_discount.ts';
import * as cancel from './cancel_invoice.ts';
import type { Event, Invoice, StructuredError } from './contract.ts';
import { errorJson, snapshot, unmatched } from './projection.ts';

export type Outcome = { snapshot: string } | { error: StructuredError };

type VerbResult = [Invoice, Event] | StructuredError;

export function run(operation: string): Outcome {
  const adapter = new Adapter();
  const issued = issue.issue_invoice(adapter);
  if (!issue.isIssued(issued)) return { error: issued };

  let current: [Invoice, Event] = issued;
  let event: Event = issued[1];

  switch (operation) {
    case 'issue_invoice':
      break;
    case 'add_discount': {
      const next = discount.add_discount(current[0], 10);
      if (!discount.isDiscounted(next)) return { error: next };
      current = [next[0], next[1]];
      event = next[1];
      break;
    }
    case 'cancel_invoice': {
      const discounted = discount.add_discount(current[0], 10);
      if (!discount.isDiscounted(discounted)) return { error: discounted };
      const next = cancel.cancel_invoice(adapter, discounted[0]);
      if (!cancel.isCancelled(next)) return { error: next };
      current = [next[0], next[1]];
      event = next[1];
      break;
    }
    default:
      return { error: unmatched(operation) };
  }
  return { snapshot: snapshot(current[0], event, operation) };
}

export function render(outcome: Outcome): string {
  return 'snapshot' in outcome ? outcome.snapshot : errorJson(outcome.error);
}

export { errorJson };
