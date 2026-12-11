// Data-driven dispatch: the table is the closed set; unknown ids fail loud.
import type { Clock, EventBus, IdGen, Invoices, Telemetry } from "./contracts.ts";
import { fail, type ErrorCode } from "./errors.ts";

export interface OpContext {
  clock: Clock;
  idGen: IdGen;
  invoices: Invoices;
  bus: EventBus;
  telemetry: Telemetry;
}

export interface Operation {
  terminal: boolean;
  error: ErrorCode;
  run(ctx: OpContext, input: unknown): unknown;
}

export const OP_IDS = ["issue_invoice", "cancel_invoice", "add_discount"] as const;

export const OPERATIONS: Record<string, Operation> = {};

export function registerOperation(id: string, op: Operation): void {
  OPERATIONS[id] = op;
}

export function dispatch(id: string, ctx: OpContext, input: unknown): unknown {
  const op = OPERATIONS[id];
  if (!op) {
    throw fail(
      "E_UNMATCHED",
      `no operation matches '${id}'`,
      `repo run op=${id} --input '{}'`,
      `valid op: ${OP_IDS.join(", ")}`,
    );
  }
  if (!op.terminal) {
    throw fail("E_INTERNAL", `operation '${id}' is not terminal`, `repo verify module=billing`);
  }
  return op.run(ctx, input);
}
