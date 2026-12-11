
export type Line = { sku: string; qty: number; unitMinor: number };
export type Status = 'issued' | 'discounted' | 'cancelled';
export type Invoice = {
  id: string;
  lines: Line[];
  subtotalMinor: number;
  discountPercent: number;
  totalMinor: number;
  status: Status;
};
export type Event = {
  name: string;
  schema: string;
  listeners: string[];
  order: number;
};
export type StructuredError = {
  code: string;
  message: string;
  reproduce: string;
  hint: string;
  retryable: boolean;
};
export type Semantic = {
  id: string;
  name: string;
  nature: string;
  value: string;
  lang: string;
  status: string;
  alternative: string;
};
export type Operation = 'issue_invoice' | 'add_discount' | 'cancel_invoice';
export const OPERATIONS: Operation[] = ['issue_invoice', 'add_discount', 'cancel_invoice'];
export const FIXED_ID = 'INV-0001';
export const FIXED_CLOCK = '2026-01-01T00:00:00Z';
