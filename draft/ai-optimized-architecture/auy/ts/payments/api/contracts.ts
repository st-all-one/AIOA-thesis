// Payments knows the billing surface, never its implementation.
import type { DomainEvent } from "../../billing/api/contracts.ts";

export interface Received {
  invoiceId: string;
  at: string;
}

export interface Payments {
  received(): Received[];
}

export interface PaymentsStore extends Payments {
  accept(received: Received): void;
}

export type Listener = (event: DomainEvent, accept: (received: Received) => void) => void;
