export const SYSTEM = "calculo-universal";
export const OPERATIONS = ["commit", "hydrate"] as const;
export const ROUND_STRATEGIES = ["NBR5891"] as const;

export interface Rational { n: bigint; d: bigint }
export interface Policy {
  sealPolicyId: string;
  encoder: string;
  roundStrategy: string;
  contextLabel: string;
  actorHash: string;
}
export interface Expression { principal: bigint; rate: Rational; time: number }
export interface Rounding { strategy: string; places: number }
export interface Ast { version: string; expression: Expression; policy: Policy; rounding: Rounding }
export interface Semantic {
  id: string; name: string; nature: string; value: string;
  lang: string; status: string; alternative: string;
}
export interface Trace { ast: Ast; finalResult: Rational; roundStrategy: string; signature: string }
export interface Projections { semantic: Semantic; json: string; summary: string; trace: Trace }
export interface StructuredError {
  code: string; message: string; reproduce: string; hint: string; retryable: boolean;
}
export interface Envelope {
  success: boolean;
  command: string;
  data: { projections: Projections } | null;
  error: StructuredError | null;
  warnings: string[];
}
export interface Port {
  now(): string;
  newId(): string;
  emit(event: string): void;
}
