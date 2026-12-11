import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { asError } from "../billing/api/errors.ts";
import { OPERATIONS, OP_IDS, dispatch, type OpContext } from "../billing/api/operations.ts";
import { ctxData } from "./ctx.ts";
import { allManifests, manifestsHash, readManifest, ROOT } from "./manifest.ts";
import { goldenPaths } from "./gen.ts";
import { VERBS } from "./verbs.ts";

export const GATE_IDS = [
  "manifest.valid",
  "token.unique",
  "surface.exports",
  "boundary.imports",
  "boundary.data",
  "test.located",
  "commands.live",
  "verify.only_gate",
  "ctx.always_verifies",
  "index.fresh",
  "gen.only_path",
  "determinism.injected",
  "errors.structured",
  "dispatch.fail_loud",
  // Conditional, not one of the 14 baseline gates; active where golden/CLI exists.
  "secrets.absent",
] as const;
const BASELINE_GATE_IDS = GATE_IDS.filter((id) => id !== "secrets.absent");
export interface GateResult {
  id: string;
  status: "pass" | "fail";
  file: string;
  line: number;
  hint: string;
  ms: number;
}

interface Outcome { ok: boolean; file: string; line: number; hint: string }
const pass = (file: string, hint: string): Outcome => ({ ok: true, file, line: 1, hint });
const bad = (file: string, line: number, hint: string): Outcome => ({ ok: false, file, line, hint });

function walk(dir: string, extensions?: string[]): string[] {
  const found: string[] = [];
  if (!existsSync(dir)) return found;
  const visit = (current: string): void => {
    for (const name of readdirSync(current).sort()) {
      const full = join(current, name);
      if (statSync(full).isDirectory()) visit(full);
      else if (!extensions || extensions.some((ext) => name.endsWith(ext))) {
        found.push(relative(ROOT, full).split(sep).join("/"));
      }
    }
  };
  visit(dir);
  return found;
}

function read(relativePath: string): string {
  return readFileSync(join(ROOT, relativePath), "utf8");
}

function lineOf(text: string, needle: string): number {
  const at = text.indexOf(needle);
  return at < 0 ? 1 : text.slice(0, at).split("\n").length;
}

const DUMMY_CTX: OpContext = {
  clock: { now: () => "" },
  idGen: { next: () => "" },
  invoices: { put: () => {}, get: () => undefined, all: () => [] },
  bus: { publish: () => {}, subscribe: () => {}, snapshot: () => [] },
  telemetry: { span: (_name, fn) => fn(), logEvent: () => {} },
};

function manifestValid(moduleId: string): Outcome {
  const manifest = readManifest(moduleId);
  const required = [
    "id", "token", "public.contracts", "public.events", "commands.test",
    "commands.verify", "commands.context", "read_first", "invariants",
    ...(moduleId === "billing" ? ["data.tables"] : []),
  ];
  for (const key of required) {
    if (!manifest.fields.has(key) || manifest.fields.get(key)?.trim() === "") {
      return bad(manifest.relativePath, lineOf(read(manifest.relativePath), `${key}:`), `missing or empty key: ${key}`);
    }
  }
  if (!/^[a-z][a-z0-9.]*$/.test(manifest.token)) return bad(manifest.relativePath, 3, "token must be lowercase token segments");
  if (manifest.id !== moduleId) return bad(manifest.relativePath, 2, `id must be ${moduleId}`);
  return pass(manifest.relativePath, "required flat keys are present");
}

function tokenUnique(moduleId: string): Outcome {
  const seen = new Map<string, string>();
  for (const manifest of allManifests()) {
    if (seen.has(manifest.token)) return bad(manifest.relativePath, 3, `duplicate token ${manifest.token}`);
    seen.set(manifest.token, manifest.id);
  }
  return pass(`${moduleId}/MANIFEST.md`, "all module tokens are unique");
}

function surfaceExports(moduleId: string): Outcome {
  for (const file of walk(join(ROOT, moduleId), [".ts"])) {
    if (file.startsWith(`${moduleId}/api/`)) continue;
    const lines = read(file).split("\n");
    const at = lines.findIndex((line) => /^\s*export\b/.test(line));
    if (at >= 0) return bad(file, at + 1, "public symbols belong in api/; register side-effects instead");
  }
  return pass(`${moduleId}/api/`, "exports confined to api/");
}

function boundaryImports(moduleId: string): Outcome {
  for (const file of walk(join(ROOT, moduleId, "use-cases"), [".ts"])) {
    const lines = read(file).split("\n");
    for (let index = 0; index < lines.length; index += 1) {
      const spec = lines[index].match(/from\s+["']([^"']+)["']/)?.[1]
        ?? lines[index].match(/import\s+["']([^"']+)["']/)?.[1];
      if (!spec) continue;
      const allowed = moduleId === "billing"
        ? spec.startsWith("../api/")
        : spec.startsWith("../api/") || spec.startsWith("../../billing/api/");
      if (!allowed) return bad(file, index + 1, `use-case import outside public api: ${spec}`);
    }
  }
  return pass(`${moduleId}/use-cases/`, "use-cases import only public api");
}

function boundaryData(moduleId: string): Outcome {
  let declared = false;
  for (const file of walk(join(ROOT, moduleId), [".ts"])) {
    const text = read(file);
    const at = text.indexOf("billing.invoices");
    if (at < 0) continue;
    if (moduleId === "billing" && file.startsWith("billing/adapters/")) {
      declared = true;
      continue;
    }
    return bad(file, lineOf(text, "billing.invoices"), "table name belongs only in billing/adapters/");
  }
  if (moduleId === "billing" && !declared) return bad("billing/adapters/memory.ts", 1, "no adapter declares billing.invoices");
  return pass(`${moduleId}/`, "data vocabulary stays behind the adapter");
}

function testLocated(moduleId: string): Outcome {
  const directory = `${moduleId}/tests`;
  const files = walk(join(ROOT, directory), [".test.ts"]);
  if (files.length === 0) return bad(directory, 1, "no colocated *.test.ts files");
  const text = files.map(read).join("\n");
  const needles = moduleId === "billing" ? [...OP_IDS] : ["InvoiceIssued", "received"];
  for (const needle of needles) {
    if (!text.includes(needle)) return bad(files[0], 1, `no test covers ${needle}`);
  }
  return pass(directory, "tests are colocated and cover the public behavior");
}

function commandsLive(moduleId: string): Outcome {
  if (!existsSync(join(ROOT, "repo"))) return bad("repo", 1, "machine entry point is missing");
  const manifest = readManifest(moduleId);
  for (const key of ["commands.test", "commands.verify", "commands.context"]) {
    const value = manifest.fields.get(key) ?? "";
    const parts = value.trim().split(/\s+/);
    if (parts[0] !== "repo" || !VERBS.some((verb) => verb === parts[1])) {
      return bad(manifest.relativePath, lineOf(read(manifest.relativePath), `${key}:`), `${key} must call a live repo verb`);
    }
    if (!value.includes(`module=${moduleId}`)) {
      return bad(manifest.relativePath, lineOf(read(manifest.relativePath), `${key}:`), `${key} must name module=${moduleId}`);
    }
    if (key === "commands.test" && !existsSync(join(ROOT, moduleId, "tests"))) {
      return bad(`${moduleId}/tests`, 1, "commands.test points to a missing test directory");
    }
  }
  return pass(manifest.relativePath, "manifest commands match implemented verbs");
}

function verifyOnlyGate(moduleId: string): Outcome {
  const source = read("tools/gates.ts");
  for (const id of BASELINE_GATE_IDS) {
    if (!source.includes(`"${id}"`)) return bad("tools/gates.ts", 1, `gate ${id} is declared but not implemented here`);
  }
  for (const file of walk(ROOT, [".ts"])) {
    if (file === "tools/gates.ts" || file.endsWith(".test.ts")) continue;
    const text = read(file);
    for (const id of BASELINE_GATE_IDS) {
      if (text.includes(`"${id}"`)) return bad(file, lineOf(text, `"${id}"`), `gate id duplicated outside tools/gates.ts: ${id}`);
    }
  }
  return pass("tools/gates.ts", `${BASELINE_GATE_IDS.length} baseline gates live in one file`);
}

function ctxAlwaysVerifies(moduleId: string): Outcome {
  for (const full of [false, true]) {
    const data = ctxData(moduleId, full);
    const keys = Object.keys(data);
    if (keys[keys.length - 1] !== "verify" || data.verify !== `repo verify module=${moduleId}`) {
      return bad("tools/ctx.ts", 1, "ctx must end with the verify command for its module");
    }
  }
  return pass("tools/ctx.ts", "ctx ends with an actionable verify command");
}

function indexFresh(moduleId: string): Outcome {
  if (!existsSync(join(ROOT, "index.json"))) return bad("index.json", 1, "index.json is missing; run repo index");
  const parsed = JSON.parse(read("index.json")) as { manifestsHash?: string; modules?: Array<{ id: string }> };
  if (parsed.manifestsHash !== manifestsHash()) {
    return bad("index.json", 1, `manifestsHash is stale; run repo index (expected ${manifestsHash()})`);
  }
  if (JSON.stringify(parsed.modules?.map((item) => item.id)) !== JSON.stringify(["billing", "payments"])) {
    return bad("index.json", 1, "index modules are missing or out of order");
  }
  return pass("index.json", "index hash matches the sorted manifests");
}

function genOnlyPath(moduleId: string): Outcome {
  const allowed = new Set<string>([...goldenPaths(), "index.json"]);
  for (const manifest of allManifests()) {
    for (const path of manifest.lists.get("generated") ?? []) allowed.add(`${manifest.id}/${path}`);
  }
  const marker = "@generated by repo gen";
  for (const file of walk(ROOT)) {
    if (file.startsWith("tools/") || file.endsWith(".md")) continue;
    const text = read(file);
    if (!text.includes(marker)) continue;
    if (!allowed.has(file)) return bad(file, lineOf(text, marker), "generated marker found outside a declared path");
  }
  for (const file of [...allowed].sort()) {
    if (!existsSync(join(ROOT, file))) return bad(file, 1, "declared generated file is missing");
    if (!read(file).includes(marker)) return bad(file, 1, "declared generated file lost its marker");
  }
  return pass(`${moduleId}/`, "generated files stay on declared paths");
}

function determinismInjected(moduleId: string): Outcome {
  const forbidden = /Date\.now|randomUUID|Math\.random|new Date\s*\(|crypto\./;
  for (const file of walk(join(ROOT, moduleId, "use-cases"), [".ts"])) {
    const lines = read(file).split("\n");
    const at = lines.findIndex((line) => forbidden.test(line));
    if (at >= 0) return bad(file, at + 1, "use-cases must use the injected Clock and IdGen");
  }
  return pass(`${moduleId}/use-cases/`, "no ambient time or randomness in use-cases");
}

function errorsStructured(moduleId: string): Outcome {
  for (const file of walk(join(ROOT, moduleId), [".ts"])) {
    const lines = read(file).split("\n");
    const at = lines.findIndex((line) => /throw\s+new\s+Error\s*\(|reject\s*\(\s*new\s+Error/.test(line));
    if (at >= 0) return bad(file, at + 1, "errors must be AppError values, not loose prose");
  }
  let thrown: unknown;
  try { dispatch("__no_such_op__", DUMMY_CTX, {}); } catch (error) { thrown = error; }
  const structured = asError(thrown).toJSON();
  for (const key of ["code", "message", "reproduce", "retryable"]) {
    if (!(key in structured)) return bad("billing/api/errors.ts", 1, `structured error is missing ${key}`);
  }
  if (structured.code !== "E_UNMATCHED") return bad("billing/api/errors.ts", 1, "expected E_UNMATCHED for an unknown id");
  return pass(`${moduleId}/`, "all thrown errors carry code, message, reproduce, retryable");
}

function dispatchFailLoud(moduleId: string): Outcome {
  const ids = Object.keys(OPERATIONS);
  if (ids.join(",") !== OP_IDS.join(",")) {
    return bad("billing/api/operations.ts", 1, `operation table must contain exactly: ${OP_IDS.join(", ")}`);
  }
  for (const id of ids) {
    const operation = OPERATIONS[id];
    if (!operation.terminal || typeof operation.run !== "function" || typeof operation.error !== "string") {
      return bad("billing/api/operations.ts", 1, `operation ${id} needs terminal, error and run`);
    }
  }
  let thrown: unknown;
  try { dispatch("__no_such_op__", DUMMY_CTX, {}); } catch (error) { thrown = error; }
  const error = asError(thrown).toJSON();
  if (error.code !== "E_UNMATCHED" || !OP_IDS.every((id) => error.hint?.includes(id))) {
    return bad("billing/api/operations.ts", 1, "unknown operation must fail with E_UNMATCHED and list valid ops");
  }
  return pass("billing/api/operations.ts", "unknown operations fail with the closed set of options");
}

// Values are redacted in output: only the gate file, line and canonical hint are reported.
const SECRET_PATTERNS: Array<{ name: string; pattern: RegExp }> = [
  { name: "email", pattern: /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/ },
  { name: "actor", pattern: /"actor"\s*:\s*"[^"]+"/ },
  { name: "private-key", pattern: /-----BEGIN (?:RSA |EC |OPENSSH |PGP )?PRIVATE KEY-----/i },
  { name: "bearer-token", pattern: /\bBearer\s+[A-Za-z0-9._~+/-]{8,}=*/i },
  { name: "api-token", pattern: /\b(?:gh[pousr]_[A-Za-z0-9]{16,}|sk-[A-Za-z0-9]{16,}|AKIA[0-9A-Z]{16})\b/ },
  { name: "credential", pattern: /\b(?:password|secret|api[_-]?key|token)\s*=\s*(?!\[REDACTED\]|REDACTED|<redacted>)[^\s&"'}]+/i },
  { name: "absolute-path", pattern: /"(?:file|path|cwd|dir|root|reproduce|hint)"\s*:\s*"(?:[A-Za-z]:\\|\/)[^"]*"/i },
  { name: "generated-artifact", pattern: /\b(?:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z)\b/i },
];

const REDACTED_HINT = "remova ator/token do golden/ctx; saídas grandes viram sha256 + seed/fixture";

function secretsAbsent(moduleId: string): Outcome {
  const paths = goldenPaths().filter((path) => path.startsWith(`golden/${moduleId}/`));
  if (paths.length === 0) return pass("golden/", "no canonical golden exists for this module");
  const payloads = paths.map((path) => ({ path, text: read(path) }));
  payloads.push({ path: "tools/ctx.ts", text: read("tools/ctx.ts") });
  for (const manifest of allManifests()) {
    if (manifest.id === moduleId) payloads.push({ path: manifest.relativePath, text: read(manifest.relativePath) });
  }
  for (const { path, text } of payloads) {
    for (const { pattern } of SECRET_PATTERNS) {
      // Match values/patterns, not vocabulary: the billing `token` field name is legitimate.
      const found = pattern.exec(text);
      if (found) {
        const line = lineOf(text, found[0]);
        return bad(path, line, REDACTED_HINT);
      }
    }
  }
  return pass(`golden/${moduleId}/`, "canonical golden and bounded ctx carry no secret values");
}

const GATES: Record<string, (moduleId: string) => Outcome> = {
  "manifest.valid": manifestValid,
  "token.unique": tokenUnique,
  "surface.exports": surfaceExports,
  "boundary.imports": boundaryImports,
  "boundary.data": boundaryData,
  "test.located": testLocated,
  "commands.live": commandsLive,
  "verify.only_gate": verifyOnlyGate,
  "ctx.always_verifies": ctxAlwaysVerifies,
  "index.fresh": indexFresh,
  "gen.only_path": genOnlyPath,
  "determinism.injected": determinismInjected,
  "errors.structured": errorsStructured,
  "dispatch.fail_loud": dispatchFailLoud,
  // Conditional gate: after the unchanged 14 baseline gates.
  "secrets.absent": secretsAbsent,
};
export function runGates(moduleId: string): GateResult[] {
  return GATE_IDS.map((id) => {
    const started = performance.now();
    let outcome: Outcome;
    try {
      outcome = GATES[id](moduleId);
    } catch (error) {
      outcome = bad("tools/gates.ts", 1, asError(error).message);
    }
    return {
      id,
      status: outcome.ok ? "pass" : "fail",
      file: outcome.file,
      line: outcome.line,
      hint: outcome.hint,
      ms: Math.round((performance.now() - started) * 100) / 100,
    };
  });
}
