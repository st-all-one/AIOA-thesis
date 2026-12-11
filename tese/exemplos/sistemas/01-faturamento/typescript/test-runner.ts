
import { test as issue } from './issue_invoice.test.ts';
import { test as discount } from './add_discount.test.ts';
import { test as cancel } from './cancel_invoice.test.ts';

const cases: [string, () => void][] = [
  ['issue_invoice', issue], ['add_discount', discount], ['cancel_invoice', cancel],
];
let failed = 0;
for (const [name, fn] of cases) {
  try {
    fn();
    process.stdout.write(`ok ${name}\n`);
  } catch (err) {
    failed++;
    process.stdout.write(`not ok ${name}: ${(err as Error).message}\n`);
  }
}
process.stdout.write(`test result: ${cases.length - failed} passed; ${failed} failed\n`);
if (failed > 0) process.exitCode = 1;
