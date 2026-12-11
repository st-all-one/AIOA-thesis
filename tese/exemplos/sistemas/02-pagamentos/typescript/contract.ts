export const SCHEMA = "event/1" as const;
export const EVENT = "InvoiceIssued" as const;
export const OPERATION = "record_received" as const;
export const ERROR_CODE = "unmatched.error" as const;


export interface InvoiceIssued {
  readonly invoice_id: string;
  readonly amountMinor: number;
}

export interface Semantic {
  readonly id: "payments.receipt";
  readonly name: string;
  readonly nature: "money";
  readonly value: string;
  readonly lang: "pt-BR";
  readonly status: "saved";
  readonly alternative: string;
}

export interface Receipt {
  readonly id: "REC-0001";
  readonly event_id: string;
  readonly invoice_id: string;
  readonly amountMinor: number;
}

export interface Receipts {
  save(receipt: Receipt): boolean;
  count(): number;
  first(): Receipt | undefined;
}

export interface Clock {
  now(): string;
}

export interface IdGen {
  next(): string;
}

export interface Listener {
  accept(schema: string, event: string, operation: string): boolean;
}

export interface AppError {
  readonly code: typeof ERROR_CODE;
  readonly message: string;
  readonly reproduce: string;
  readonly hint: string;
  readonly retryable: false;
}

export function unmatched(): AppError {
  return {
    code: ERROR_CODE,
    message: "Evento sem correspondência.",
    reproduce: "pagamentos run record_received --json",
    hint: "Opções: schema event/1, evento InvoiceIssued, listener record_received",
    retryable: false,
  };
}

export interface Hasher {
  digest(canonical: string): string;
}

export function eventId(canonical: string, hasher: Hasher): string {
  return hasher.digest(canonical);
}


export function semantic(invoice: InvoiceIssued): Semantic {
  const reais = Math.floor(invoice.amountMinor / 100);
  const cents = invoice.amountMinor % 100;
  return {
    id: "payments.receipt",
    name: "Recebimento REC-0001",
    nature: "money",
    value: `R$ ${reais},${String(cents).padStart(2, "0")}`,
    lang: "pt-BR",
    status: "saved",
    alternative: `recebimento da nota ${invoice.invoice_id}, sem dados de pagador`,
  };
}
