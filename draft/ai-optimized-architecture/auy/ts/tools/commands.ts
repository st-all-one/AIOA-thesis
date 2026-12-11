// One JSON envelope on stdout, exit code by error class, logs only on stderr.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { asError, EXIT_BY_CODE, fail, type AppError, type ErrorCode } from "../billing/api/errors.ts";
import type { DomainEvent, Invoice } from "../billing/api/contracts.ts";
import { docFromInvoice } from "../billing/api/invoice-doc.ts";
import { PROJECTION_IDS, project, type ProjectionContext } from "../billing/api/projections.ts";
import { OP_IDS } from "../billing/api/operations.ts";
import { createApp } from "../billing/api/registry.ts";
import { wirePayments } from "../payments/api/registry.ts";
import "../billing/composition.ts";
import "../payments/composition.ts";
import { ctxData } from "./ctx.ts";
import { applyGen } from "./gen.ts";
import { runGates } from "./gates.ts";
import { allManifests, manifestsHash, MODULES, ROOT } from "./manifest.ts";
import { VERBS } from "./verbs.ts";

export interface Envelope {
  success: boolean;
  command: string;
  data?: Record<string, unknown>;
  error?: Record<string, unknown>;
  warnings: string[];
}

export interface Result { envelope: Envelope; exitCode: number }

interface Parsed {
  named: Map<string, string[]>;
  flags: Set<string>;
  input?: unknown;
}

const ALLOWED_KEYS: Record<string, readonly string[]> = {
  index: ["module"], ctx: ["module"], test: ["module"], verify: ["module"], run: ["op", "projection"],
};
const ALLOWED_FLAGS: Record<string, readonly string[]> = {
  index: ["all"], ctx: ["full"], test: ["all"], verify: ["all"], run: [], gen: ["check"],
};

function distance(a: string, b: string): number {
  let previous = Array.from({ length: b.length + 1 }, (_, index) => index);
  for (let i = 1; i <= a.length; i += 1) {
    const current = [i];
    for (let j = 1; j <= b.length; j += 1) {
      current[j] = Math.min(current[j - 1] + 1, previous[j] + 1, previous[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    }
    previous = current;
  }
  return previous[b.length];
}

function suggest(value: string, allowed: readonly string[]): string {
  let best = allowed[0];
  let bestDistance = distance(value, best);
  for (const candidate of allowed.slice(1)) {
    const next = distance(value, candidate);
    if (next < bestDistance) { best = candidate; bestDistance = next; }
  }
  return best;
}

function parseArgs(tokens: string[], command: string): Parsed {
  const parsed: Parsed = { named: new Map(), flags: new Set() };
  for (let index = 0; index < tokens.length; index += 1) {
    const token = tokens[index];
    if (token === "--all" || token === "--full" || token === "--check") {
      parsed.flags.add(token.slice(2));
    } else if (token === "--input") {
      index += 1;
      const raw = tokens[index];
      if (raw === undefined) throw fail("E_SCHEMA", "--input needs a JSON value", `repo ${command} --input '{...}'`);
      try {
        parsed.input = JSON.parse(raw);
      } catch {
        throw fail("E_SCHEMA", "--input is not valid JSON", `repo ${command} --input '{"sku":"A","amountMinor":1000}'`);
      }
    } else if (token.startsWith("--")) {
      throw fail("E_INVALID", `unknown flag '${token}'`, `repo ${command}`, "valid flags: --all, --full, --check");
    } else if (token.includes("=")) {
      const at = token.indexOf("=");
      const key = token.slice(0, at);
      for (const value of token.slice(at + 1).split(",")) {
        const values = parsed.named.get(key) ?? [];
        values.push(value);
        parsed.named.set(key, values);
      }
    } else {
      throw fail("E_INVALID", `positional value '${token}' is not supported`, `repo ${command} module=billing`,
        "use module=billing, repeated keys or module=billing,payments; space-separated lists do not exist");
    }
  }
  for (const key of parsed.named.keys()) {
    if (!ALLOWED_KEYS[command]?.includes(key)) {
      throw fail("E_INVALID", `key '${key}' is not allowed for ${command}`, `repo ${command}`,
        `valid keys: ${ALLOWED_KEYS[command]?.join(", ") || "none"}`);
    }
  }
  for (const flag of parsed.flags) {
    if (!ALLOWED_FLAGS[command]?.includes(flag)) {
      throw fail("E_INVALID", `flag '--${flag}' is not allowed for ${command}`, `repo ${command}`,
        `valid flags: ${ALLOWED_FLAGS[command]?.map((name) => `--${name}`).join(", ") || "none"}`);
    }
  }
  return parsed;
}

function single(parsed: Parsed, key: string, allowed: readonly string[], required: boolean, code: ErrorCode = "E_INVALID"): string | undefined {
  const values = parsed.named.get(key) ?? [];
  if (values.length === 0) {
    if (required) throw fail("E_INVALID", `${key} is required`, `repo run ${key}=${allowed[0]}`);
    return undefined;
  }
  if (values.length > 1) throw fail("E_INVALID", `${key} accepts one value`, `repo run ${key}=${allowed[0]}`, "use one value, not a list");
  const value = values[0];
  if (!allowed.some((item) => item === value)) {
    throw fail(code, `no ${key} matches '${value}'`, `repo run ${key}=${allowed[0]}`,
      `valid ${key}: ${allowed.join(", ")}; did you mean ${suggest(value, allowed)}?`);
  }
  return value;
}

function selectedModules(parsed: Parsed, defaultAll: boolean): string[] {
  const values = parsed.named.get("module") ?? [];
  if (values.length === 0) {
    if (parsed.flags.has("all") || defaultAll) return [...MODULES];
    throw fail("E_INVALID", "module is required", "repo verify --all", "hint: use module=billing or --all");
  }
  const selected: string[] = [];
  for (const value of values) {
    if (!MODULES.some((module) => module === value)) {
      throw fail("E_INVALID", `'module=${value}' is not allowed`, "repo ctx module=billing",
        `valid module: ${MODULES.join(", ")}; did you mean ${suggest(value, MODULES)}?`);
    }
    if (!selected.includes(value)) selected.push(value);
  }
  return selected;
}

function ok(command: string, data: Record<string, unknown>): Result {
  return { envelope: { success: true, command, data, warnings: [] }, exitCode: 0 };
}

function failed(command: string, error: AppError, extra: Record<string, unknown> = {}): Result {
  return {
    envelope: { success: false, command, error: { ...error.toJSON(), ...extra }, warnings: [] },
    exitCode: EXIT_BY_CODE[error.code] ?? 70,
  };
}

function indexCommand(parsed: Parsed): Result {
  const indexed = selectedModules(parsed, false);
  const hash = manifestsHash();
  const payload = {
    "@generated by repo gen": true,
    version: 1,
    modules: allManifests().map((manifest) => ({ id: manifest.id, token: manifest.token, path: manifest.relativePath })),
    manifestsHash: hash,
  };
  writeFileSync(join(ROOT, "index.json"), `${JSON.stringify(payload, null, 2)}\n`, "utf8");
  return ok("index", { written: "index.json", indexed, manifestsHash: hash });
}

function ctxCommand(parsed: Parsed): Result {
  if (parsed.flags.has("all")) throw fail("E_INVALID", "ctx takes exactly one module", "repo ctx module=billing");
  const module = single(parsed, "module", MODULES, true) as string;
  return ok("ctx", ctxData(module, parsed.flags.has("full")));
}

function testFiles(module: string): string[] {
  const directory = join(ROOT, module, "tests");
  if (!existsSync(directory)) return [];
  return readdirSync(directory).filter((name) => name.endsWith(".test.ts")).sort()
    .map((name) => join(directory, name));
}

function testCommand(parsed: Parsed): Result {
  const modules = selectedModules(parsed, true);
  const files = modules.flatMap(testFiles);
  const child = spawnSync(process.execPath, ["--experimental-strip-types", "--test", ...files], {
    cwd: ROOT,
    encoding: "utf8",
  });
  if (child.stdout) process.stderr.write(child.stdout);
  if (child.stderr) process.stderr.write(child.stderr);
  const output = `${child.stdout ?? ""}${child.stderr ?? ""}`;
  const data = {
    files: files.map((file) => relative(ROOT, file).split(sep).join("/")),
    passed: Number(output.match(/# pass (\d+)/)?.[1] ?? 0),
    failed: Number(output.match(/# fail (\d+)/)?.[1] ?? 0),
    ok: child.status === 0,
  };
  if (child.status !== 0) return failed("test", fail("E_INTERNAL", "tests failed", "repo test --all"), data);
  return ok("test", data);
}

function verifyCommand(parsed: Parsed): Result {
  const modules = selectedModules(parsed, false);
  const reports = modules.map((module) => ({ module, gates: runGates(module) }));
  const failures = reports.flatMap((report) => report.gates.filter((gate) => gate.status === "fail")
    .map((gate) => `${report.module}:${gate.id}`));
  const totalMs = Math.round(reports.reduce((sum, report) =>
    sum + report.gates.reduce((subtotal, gate) => subtotal + gate.ms, 0), 0) * 100) / 100;
  const data = { modules, gates: modules.length === 1 ? reports[0].gates : reports, totalMs };
  if (failures.length > 0) {
    return failed("verify", fail("E_SCHEMA", `gates failed: ${failures.join(", ")}`,
      `repo verify module=${modules[0]}`, "hint: read each gate's file, line and hint"), data);
  }
  return ok("verify", data);
}

function runCommand(parsed: Parsed): Result {
  const op = single(parsed, "op", OP_IDS, true, "E_UNMATCHED") as string;
  const projection = single(parsed, "projection", PROJECTION_IDS, false, "E_UNMATCHED");
  if (parsed.input === undefined) {
    throw fail("E_SCHEMA", "--input is required", `repo run op=${op} --input '{"sku":"A","amountMinor":1000}'`);
  }
  const app = createApp();
  if (op !== "issue_invoice") app.invoicing.issue({ sku: "A", amountMinor: 1000 });
  const payments = wirePayments(app.bus);
  const offset = app.bus.snapshot().length;
  let invoice: Invoice;
  if (op === "issue_invoice") invoice = app.invoicing.issue(parsed.input);
  else if (op === "cancel_invoice") invoice = app.invoicing.cancel(parsed.input);
  else invoice = app.invoicing.addDiscount(parsed.input);
  const events = app.bus.snapshot().slice(offset);
  const last = events[events.length - 1];
  if (!last) throw fail("E_INTERNAL", "operation published no event", `repo run op=${op}`);
  const context: ProjectionContext = { invoice, events, doc: docFromInvoice(invoice, last as DomainEvent) };
  const ids = projection ? [projection] : [...PROJECTION_IDS];
  const projections: Record<string, unknown> = {};
  for (const id of ids) projections[id] = project(id, context);
  return ok("run", { op, invoice, event: last, projections, paymentsReceived: payments.received() });
}

function genCommand(parsed: Parsed): Result {
  const check = parsed.flags.has("check");
  const files = applyGen(check, execute);
  return ok("gen", { files, check, manifestsHash: manifestsHash() });
}

export function execute(argv: string[]): Result {
  const command = argv[0] ?? "";
  try {
    if (!VERBS.some((verb) => verb === command)) {
      throw fail("E_INVALID", `unknown verb '${command}'`, "repo ctx module=billing",
        `valid verbs: ${VERBS.join(", ")}; did you mean ${suggest(command, VERBS)}?`);
    }
    const parsed = parseArgs(argv.slice(1), command);
    if (command === "index") return indexCommand(parsed);
    if (command === "ctx") return ctxCommand(parsed);
    if (command === "test") return testCommand(parsed);
    if (command === "verify") return verifyCommand(parsed);
    if (command === "run") return runCommand(parsed);
    return genCommand(parsed);
  } catch (error) {
    return failed(command, asError(error));
  }
}
