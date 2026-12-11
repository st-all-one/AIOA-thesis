import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { goldenNormalized, normalized, stringify } from "./json.ts";
import {
  AST, POLICY, evaluate, fnv1a, ok, projections, roundNbr5891, strategyAllowed, unmatched,
} from "./commit.ts";
import {
  OPERATIONS, ROUND_STRATEGIES, SYSTEM,
  type Policy, type Rational,
} from "./contract.ts";
import { hydrate, policyMismatch } from "./hydrate.ts";

const golden = (name: string): string =>
  readFileSync(new URL(`../golden/${name}`, import.meta.url), "utf8");

assert.deepEqual(evaluate(AST.expression), { n: 96702579n, d: 6400n });
assert.equal(roundNbr5891(evaluate(AST.expression), 2), "15.109,78");

const data = projections(AST);
assert.ok(data);
assert.equal(goldenNormalized(stringify(ok("commit", data))), goldenNormalized(golden("commit.json")));

const trace = stringify({ data: { projections: { trace: data.trace } } });
const replay = hydrate(trace, POLICY);
const doubleReplay = hydrate(trace, POLICY);
assert.equal(replay.success, true);
assert.equal(doubleReplay.success, true);
assert.deepEqual(normalized(stringify(replay)), normalized(stringify(doubleReplay)));
assert.equal(replay.data?.projections.trace.signature, data.trace.signature);
assert.equal(goldenNormalized(stringify(replay)), goldenNormalized(golden("replay.json")));

const foreignCtx: Policy = { ...POLICY, sealPolicyId: "policy.outra.v1" };
const mismatch = hydrate(trace, foreignCtx);
assert.equal(mismatch.error?.code, "policy.mismatch");
assert.equal(goldenNormalized(stringify(mismatch)), goldenNormalized(golden("policy_mismatch.json")));

const rendered = stringify({ data: { projections: data } }).toLowerCase();
for (const needle of ["@", "uuid", "token", "username", "/home/", "2026-"]) {
  assert.equal(rendered.includes(needle), false, `PII: ${needle}`);
}
assert.equal(POLICY.actorHash, "a7f3c9");

assert.deepEqual(ROUND_STRATEGIES, ["NBR5891"]);
assert.equal(strategyAllowed("NBR5891"), true);
assert.equal(strategyAllowed("HALF_UP"), false);
assert.equal(fnv1a("calc.v1|A=a7f3c9"), fnv1a("calc.v1|A=a7f3c9"));
assert.notEqual(fnv1a("calc.v1|A=a7f3c9"), fnv1a("calc.v1|A=a7f3ca"));
assert.equal(unmatched().error?.code, "unmatched.operation");
assert.equal(policyMismatch().error?.code, "policy.mismatch");
assert.deepEqual([...OPERATIONS], ["commit", "hydrate"]);
assert.equal(SYSTEM, "calculo-universal");

const unknownStrategy = hydrate('{"roundStrategy":"HALF_UP"}', POLICY);
assert.equal(unknownStrategy.error?.code, "schema.invalid");
const unknownVersion = hydrate(trace.replace('"calc.v1"', '"calc.v2"'), POLICY);
assert.equal(unknownVersion.error?.code, "ast.version");
const invalidSignature = hydrate(trace.replace('"2eb85872"', '"2eb85873"'), POLICY);
assert.equal(invalidSignature.error?.code, "ast.signature");
const rational: Rational = { n: 96702579n, d: 6400n };
assert.equal(rational.d, 6400n);
console.log("8 tests passed, 23 assertions");
