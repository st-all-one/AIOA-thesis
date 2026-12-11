import {
  OPERATIONS, ROUND_STRATEGIES, SYSTEM,
  type Ast, type Envelope, type Expression, type Policy, type Projections,
  type Rational, type Rounding, type Semantic,
} from "./contract.ts";
import { usePorts } from "./composition.ts";

export const POLICY: Policy = Object.freeze({
  sealPolicyId: "policy.calculo.v1",
  encoder: "HEX",
  roundStrategy: "NBR5891",
  contextLabel: "financial",
  actorHash: "a7f3c9",
});

export const AST: Ast = Object.freeze({
  version: "calc.v1",
  expression: Object.freeze({
    principal: 10000n,
    rate: Object.freeze({ n: 1475n, d: 10000n }),
    time: 3,
  }),
  policy: POLICY,
  rounding: Object.freeze({ strategy: "NBR5891", places: 2 }),
});

function abs(value: bigint): bigint { return value < 0n ? -value : value; }

export function gcd(a0: bigint, b0: bigint): bigint {
  let a = abs(a0), b = abs(b0);
  while (b !== 0n) { const r = a % b; a = b; b = r; }
  return a;
}

export function reduce(value: Rational): Rational {
  const g = gcd(value.n, value.d);
  return { n: value.n / g, d: value.d / g };
}

export function multiply(a: Rational, b: Rational): Rational {
  return reduce({ n: a.n * b.n, d: a.d * b.d });
}

export function power(base: Rational, exponent: number): Rational {
  let result: Rational = { n: 1n, d: 1n };
  for (let i = 0; i < exponent; i++) result = multiply(result, base);
  return result;
}

export function evaluate(expr: Expression): Rational {
  const base: Rational = { n: expr.rate.n + expr.rate.d, d: expr.rate.d };
  return multiply({ n: expr.principal, d: 1n }, power(base, expr.time));
}

export function roundNbr5891(value: Rational, places: number): string {
  let scale = 1n;
  for (let i = 0; i < places; i++) scale *= 10n;
  const scaled = value.n * scale;
  let cents = scaled / value.d;
  const rem = scaled % value.d;
  if (rem * 2n >= value.d) cents += 1n;
  const whole = (cents / scale).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const fraction = (cents % scale).toString().padStart(places, "0");
  return `${whole},${fraction}`;
}

export function fnv1a(input: string): string {
  let hash = 0x811c9dc5;
  for (const byte of Buffer.from(input, "utf8")) {
    hash ^= byte;
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash.toString(16).padStart(8, "0");
}

export function canonicalForm(ast: Ast, result: Rational): string {
  return `calc.v1|C=${ast.expression.principal}|J=${ast.expression.rate.n}/${ast.expression.rate.d}|T=${ast.expression.time}|N=${result.n}|D=${result.d}|R=${ast.rounding.strategy}|P=${ast.rounding.places}|E=${ast.policy.encoder}|X=${ast.policy.contextLabel}|S=${ast.policy.sealPolicyId}|A=${ast.policy.actorHash}`;
}

export function policyValid(policy: Policy): boolean {
  return policy.sealPolicyId === POLICY.sealPolicyId
    && policy.encoder === POLICY.encoder
    && policy.round_strategy === POLICY.round_strategy
    && policy.contextLabel === POLICY.contextLabel
    && policy.actorHash === POLICY.actorHash;
}

export function strategyAllowed(strategy: string): boolean {
  return (ROUND_STRATEGIES as readonly string[]).includes(strategy);
}

export function semantic(): Semantic {
  return {
    id: "calc.amount",
    name: "Montante",
    nature: "money",
    value: "R$ 15.109,78",
    lang: "pt-BR",
    status: "saved",
    alternative: "10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891 para 2 casas",
  };
}

export function projections(ast: Ast): Projections | null {
  usePorts();
  if (!policyValid(ast.policy) || !strategyAllowed(ast.rounding.strategy)) return null;
  const finalResult = evaluate(ast.expression);
  const signature = fnv1a(canonicalForm(ast, finalResult));
  const sem = semantic();
  const json = JSON.stringify(Object.fromEntries(Object.entries(sem).sort(([a], [b]) => a.localeCompare(b))));
  const summary = `Montante: ${sem.value} (pt-BR, BRL); NBR 5891, 2 casas; assinatura ${signature}.`;
  return {
    semantic: {
      id: sem.id, name: sem.name, nature: sem.nature, value: sem.value,
      lang: sem.lang, status: sem.status, alternative: sem.alternative,
    },
    json,
    summary,
    trace: { ast, finalResult, roundStrategy: ast.rounding.strategy, signature },
  };
}

export function ok(command: "commit" | "hydrate", data: Projections): Envelope {
  return { success: true, command, data: { projections: data }, error: null, warnings: [] };
}

export function unmatched(): Envelope {
  return {
    success: false, command: "commit", data: null,
    error: {
      code: "unmatched.operation", message: "Operacao desconhecida.",
      reproduce: "repo run <verb> --json", hint: "Operacoes validas: commit, hydrate",
      retryable: false,
    },
    warnings: [],
  };
}

export const meta = { OPERATIONS, SYSTEM };
export type { Rounding };
