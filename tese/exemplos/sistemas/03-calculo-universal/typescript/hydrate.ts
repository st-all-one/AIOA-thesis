import { canonicalForm, evaluate, fnv1a, ok, projections, strategyAllowed, AST, POLICY } from "./commit.ts";
import type { Ast, Envelope, Policy, Rational } from "./contract.ts";

function failure(code: string, message: string, reproduce: string, hint: string): Envelope {
  return {
    success: false, command: "hydrate", data: null,
    error: { code, message, reproduce, hint, retryable: false },
    warnings: [],
  };
}

export function policyMismatch(): Envelope {
  return failure(
    "policy.mismatch", "Politica selada divergente.",
    "repo run hydrate --json", "Use a politica selada do traco.",
  );
}

function field(json: string, name: string): string | null {
  const needle = `"${name}":`;
  let from = 0;
  while (true) {
    const index = json.indexOf(needle, from);
    if (index < 0) return null;
    const rest = json.slice(index + needle.length);
    const quote = rest.indexOf('"');
    if (quote < 0) { from = index + needle.length; continue; }
    const value = rest.slice(quote + 1);
    const end = value.indexOf('"');
    if (end >= 0) return value.slice(0, end);
    from = index + needle.length;
  }
}

function integerField(json: string, name: string): bigint | null {
  const needle = `"${name}":`;
  const index = json.indexOf(needle);
  if (index < 0) return null;
  const match = /^-?\d+/.exec(json.slice(index + needle.length));
  return match ? BigInt(match[0]) : null;
}

function tracePolicy(json: string): Policy | null {
  const sealPolicyId = field(json, "sealPolicyId");
  const encoder = field(json, "encoder");
  const roundStrategy = field(json, "roundStrategy");
  const contextLabel = field(json, "contextLabel");
  const actorHash = field(json, "actorHash");
  if (!sealPolicyId || !encoder || !roundStrategy || !contextLabel || !actorHash) return null;
  return { sealPolicyId, encoder, roundStrategy, contextLabel, actorHash };
}

function policiesEqual(a: Policy, b: Policy): boolean {
  return a.sealPolicyId === b.sealPolicyId && a.encoder === b.encoder
    && a.roundStrategy === b.roundStrategy && a.contextLabel === b.contextLabel
    && a.actorHash === b.actorHash;
}

function traceAst(json: string, policy: Policy): Ast | null {
  const principal = integerField(json, "principal");
  const n = integerField(json, "n");
  const d = integerField(json, "d");
  const time = integerField(json, "time");
  const strategy = field(json, "strategy");
  const places = integerField(json, "places");
  const version = field(json, "version");
  if (principal === null || n === null || d === null || time === null || d === 0n) return null;
  if (strategy === null || places === null || version !== AST.version) return null;
  if (strategy !== policy.roundStrategy) return null;
  return {
    version: AST.version,
    expression: { principal, rate: { n, d }, time: Number(time) },
    policy: { ...policy },
    rounding: { strategy, places: Number(places) },
  };
}

export function hydrate(json: string, ctx: Policy = POLICY): Envelope {
  const strategy = field(json, "roundStrategy");
  if (strategy === null) {
    return failure("schema.invalid", "Traco sem estrategia de arredondamento.",
      "repo run hydrate --json", "Reemita o traco com roundStrategy explicito.");
  }
  if (!strategyAllowed(strategy)) {
    return failure("schema.invalid", "Estrategia de arredondamento nao reconhecida.",
      "repo run hydrate --json", "Use NBR5891.");
  }
  if (field(json, "version") !== AST.version
    || field(json, "strategy") !== AST.rounding.strategy
    || integerField(json, "places") === null) {
    return failure("ast.version", "Schema da AST desconhecido.",
      "repo run hydrate --json", "Use o schema calc.v1.");
  }
  const tracePolicyValue = tracePolicy(json);
  if (!tracePolicyValue) {
    return failure("schema.invalid", "Politica selada ausente do traco.",
      "repo run hydrate --json", "Reemita o traco com a politica selada completa.");
  }
  if (!policiesEqual(tracePolicyValue, POLICY)) return policyMismatch();
  const signature = field(json, "signature");
  if (signature === null) {
    return failure("schema.invalid", "Traco sem assinatura.",
      "repo run hydrate --json", "Reemita o traco com assinatura.");
  }
  const expected = fnv1a(canonicalForm({
    version: AST.version, expression: AST.expression,
    policy: tracePolicyValue, rounding: AST.rounding,
  }, evaluate(AST.expression)));
  if (signature !== expected) {
    return failure("ast.signature", "Assinatura da AST divergente.",
      "repo run hydrate --json", "Reemita o traco com a assinatura da politica selada.");
  }
  if (!policiesEqual(ctx, tracePolicyValue)) return policyMismatch();
  const ast = traceAst(json, tracePolicyValue);
  if (!ast) {
    return failure("schema.invalid", "AST do traco invalida.",
      "repo run hydrate --json", "Reemita o traco com AST completa.");
  }
  const replay = projections(ast);
  return replay ? ok("hydrate", replay) : policyMismatch();
}

export type { Rational };
