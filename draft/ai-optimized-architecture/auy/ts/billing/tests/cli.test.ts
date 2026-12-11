import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "../../tools/manifest.ts";
import { runGates } from "../../tools/gates.ts";
import { execute, type Result } from "../../tools/commands.ts";
import { GATE_IDS } from "../../tools/gates.ts";

function dataOf(result: Result): Record<string, unknown> {
  assert.ok(result.envelope.data, "expected a data envelope");
  return result.envelope.data;
}

function errorOf(result: Result): Record<string, unknown> {
  assert.ok(result.envelope.error, "expected an error envelope");
  return result.envelope.error;
}

// Validated narrowing at the in-process envelope boundary, not a trust-everything cast.
function arrayOf(value: unknown): unknown[] {
  assert.ok(Array.isArray(value));
  return value;
}

function objectOf(value: unknown): Record<string, unknown> {
  assert.ok(typeof value === "object" && value !== null);
  return value as Record<string, unknown>;
}
test("ctx is bounded, explains drops and ends with verify", () => {
  const result = execute(["ctx", "module=billing"]);
  assert.equal(result.exitCode, 0);
  const data = dataOf(result);
  assert.equal(arrayOf(data.read_first).length, 3);
  assert.equal(arrayOf(data.dropped).length, 2);
  assert.equal(Object.keys(data).at(-1), "verify");
  assert.equal(data.verify, "repo verify module=billing");
  const full = dataOf(execute(["ctx", "module=billing", "--full"]));
  assert.equal(arrayOf(full.read_first).length, 5);
  assert.deepEqual(full.dropped, []);
});

test("secrets.absent rejects an injected golden secret without echoing it and is removable", () => {
  const target = "golden/billing/add_discount.json";
  const original = readFileSync(join(ROOT, target), "utf8");
  const secret = "alice@example.com";
  // Assembled at runtime so the test's own source is not flagged as a leak.
  const token = "sk-live" + "-abcdefghijklmnopqrstuvwxyz0123456789";
  try {
    writeFileSync(join(ROOT, target), `${original.slice(0, -2)},"leak":"${secret} ${token}"}\n`, "utf8");
    const failed = execute(["verify", "module=billing"]);
    assert.equal(failed.envelope.success, false);
    assert.ok(failed.envelope.error, "expected an error envelope");
    const gate = arrayOf(failed.envelope.error.gates).map(objectOf).find((entry) => entry.id === "secrets.absent");
    assert.ok(gate, "expected the conditional secrets gate to report");
    assert.equal(gate.status, "fail");
    assert.equal(gate.file, target);
    assert.equal(String(gate.hint), "remova ator/token do golden/ctx; saídas grandes viram sha256 + seed/fixture");
    assert.equal(JSON.stringify(failed.envelope).includes(secret), false);
    assert.equal(JSON.stringify(failed.envelope).includes(token), false);

    writeFileSync(join(ROOT, target), original, "utf8");
    // The conditional gate is opt-in: without canonical golden it is skipped,
    // and all fourteen baseline gates remain green.
    const baseline = runGates("billing").filter((gateResult) => gateResult.id !== "secrets.absent");
    assert.deepEqual(baseline.map((gateResult) => gateResult.status), Array(14).fill("pass"));
    const green = execute(["verify", "module=billing"]);
    assert.equal(green.envelope.success, true);
  } finally {
    writeFileSync(join(ROOT, target), original, "utf8");
  }
});

test("closed sets return lists and suggestions, never prose errors", () => {
  const module = execute(["ctx", "module=nope"]);
  assert.equal(module.exitCode, 2);
  assert.equal(errorOf(module).code, "E_INVALID");
  assert.match(String(errorOf(module).hint), /valid module: billing, payments/);
  const op = execute(["run", "op=nope", "--input", "{}"]);
  assert.equal(op.exitCode, 2);
  assert.equal(errorOf(op).code, "E_UNMATCHED");
  assert.match(String(errorOf(op).hint), /issue_invoice, cancel_invoice, add_discount/);
  const projection = execute(["run", "op=issue_invoice", "--input", '{"sku":"A","amountMinor":1000}', "projection=nope"]);
  assert.equal(projection.exitCode, 2);
  assert.match(String(errorOf(projection).hint), /json, summary, trace, semantic/);
  const spaced = execute(["ctx", "module=billing", "payments"]);
  assert.equal(spaced.exitCode, 2);
  assert.match(String(errorOf(spaced).hint), /space-separated lists do not exist/);
  const missingAll = execute(["verify"]);
  assert.equal(missingAll.exitCode, 2);
  assert.match(String(errorOf(missingAll).hint), /--all/);
});

test("verify executes all fourteen gates in declaration order", () => {
  const result = execute(["verify", "module=billing"]);
  assert.equal(result.envelope.success, true);
  const gates = arrayOf(dataOf(result).gates);
  assert.deepEqual(gates.map((gate) => objectOf(gate).id), [...GATE_IDS]);
  assert.ok(gates.every((gate) => objectOf(gate).status === "pass"));
  assert.ok(gates.every((gate) => {
    const entry = objectOf(gate);
    return String(entry.file).length > 0 && Number(entry.line) >= 1 && String(entry.hint).length > 0;
  }));
  assert.ok(typeof dataOf(result).totalMs === "number");
});

test("run executes the data-driven dispatch, event bus and projections", () => {
  const issue = execute(["run", "op=issue_invoice", "--input", '{"sku":"A","amountMinor":1000}']);
  assert.equal(issue.envelope.success, true);
  const issueData = dataOf(issue);
  assert.equal(objectOf(issueData.invoice).id, "INV-0001");
  assert.equal(objectOf(issueData.event).type, "InvoiceIssued");
  assert.deepEqual(Object.keys(objectOf(issueData.projections)), ["json", "summary", "trace", "semantic"]);
  assert.deepEqual(issueData.paymentsReceived, [{ invoiceId: "INV-0001", at: "2026-01-02T03:04:05Z" }]);
  const discount = dataOf(execute(["run", "op=add_discount", "--input", '{"id":"INV-0001","percent":10}']));
  assert.equal(objectOf(discount.invoice).totalMinor, 900);
  const cancel = dataOf(execute(["run", "op=cancel_invoice", "--input", '{"id":"INV-0001"}']));
  assert.equal(objectOf(cancel.invoice).status, "cancelled");
  const traced = dataOf(execute(["run", "op=issue_invoice", "--input", '{"sku":"A","amountMinor":1000}', "projection=trace"]));
  assert.deepEqual(Object.keys(objectOf(traced.projections)), ["trace"]);
});

test("semantic is accepted as an explicit CLI projection", () => {
  const result = execute(["run", "op=issue_invoice", "--input", '{"sku":"A","amountMinor":1000}', "projection=semantic"]);
  assert.equal(result.envelope.success, true);
  const projections = objectOf(dataOf(result).projections);
  assert.deepEqual(Object.keys(projections), ["semantic"]);
  const nodes = projections.semantic as Array<Record<string, unknown>>;
  assert.equal(nodes.length, 7);
  assert.ok(nodes.every((node) => node.lang === "pt-BR" && typeof node.id === "string"));
  assert.equal(JSON.stringify(nodes).includes("alice@example.com"), false);
});

test("identical input yields byte-identical output", () => {
  const argv = ["run", "op=issue_invoice", "--input", '{"sku":"A","amountMinor":1000}'];
  assert.equal(JSON.stringify(execute(argv).envelope), JSON.stringify(execute(argv).envelope));
});
