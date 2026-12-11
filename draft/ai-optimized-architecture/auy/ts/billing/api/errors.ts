// Every failure is data: code, message, reproduce, optional hint, retryable.
export type ErrorCode =
  | "E_UNMATCHED"
  | "E_INVALID"
  | "E_NOT_FOUND"
  | "E_CONFLICT"
  | "E_SCHEMA"
  | "E_INTERNAL";

export interface StructuredError {
  code: ErrorCode;
  message: string;
  reproduce: string;
  hint?: string;
  retryable: boolean;
}

export class AppError extends Error implements StructuredError {
  readonly code: ErrorCode;
  readonly reproduce: string;
  readonly hint?: string;
  readonly retryable: boolean;

  constructor(code: ErrorCode, message: string, reproduce: string, hint?: string, retryable = false) {
    super(message);
    this.name = "AppError";
    this.code = code;
    this.reproduce = reproduce;
    this.hint = hint;
    this.retryable = retryable;
  }

  toJSON(): StructuredError {
    const out: StructuredError = {
      code: this.code,
      message: this.message,
      reproduce: this.reproduce,
      retryable: this.retryable,
    };
    if (this.hint !== undefined) out.hint = this.hint;
    return out;
  }
}

export function fail(
  code: ErrorCode,
  message: string,
  reproduce: string,
  hint?: string,
): AppError {
  return new AppError(code, message, reproduce, hint, false);
}

export function asError(value: unknown): AppError {
  if (value instanceof AppError) return value;
  return new AppError("E_INTERNAL", "unexpected internal failure", "rerun the same command", String(value));
}

export const EXIT_BY_CODE: Readonly<Record<string, number>> = Object.freeze({
  E_UNMATCHED: 2,
  E_INVALID: 2,
  E_NOT_FOUND: 3,
  E_CONFLICT: 4,
  E_IO: 5,
  E_TIMEOUT: 6,
  E_CONFIG: 7,
  E_SCHEMA: 8,
  E_INTERNAL: 70,
});
