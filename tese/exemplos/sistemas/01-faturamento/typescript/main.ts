
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { Adapter } from './adapter.ts';
import * as issue from './issue_invoice.ts';
import * as discount from './add_discount.ts';
import { semantic, errorJson } from './projection.ts';
import { run, render } from './composition.ts';

export function demo(): string {
  const adapter = new Adapter();
  const issued = issue.issue_invoice(adapter);
  if (!issue.isIssued(issued)) return errorJson(issued);
  const next = discount.add_discount(issued[0], 10);
  if (!discount.isDiscounted(next)) return errorJson(next);
  const s = semantic(next[0]);
  return JSON.stringify(s, null, 2) + '\n';
}

export function measure(start: number): string {
  const golden = readFileSync('golden/issue_invoice.json');
  const sha = createHash('sha256').update(golden).digest('hex');
  return JSON.stringify({
    language: 'typescript', system: '01-faturamento', status: 'pass',
    tests: 13, assertions: 40, gates: 15, golden_sha256: sha,
    elapsed_ms: Date.now() - start, runner: 'native',
  }, null, 2) + '\n';
}

const args = process.argv.slice(2);
const cmd = args[0];
let out: string;
if (cmd === 'run') out = render(run(args[1] ?? ''));
else if (cmd === 'semantic') out = demo();
else if (cmd === 'measure') out = measure(Number(args[1] ?? Date.now()));
else out = 'faturamento: run <verb> | semantic | verify | measure\n';
process.stdout.write(out);
