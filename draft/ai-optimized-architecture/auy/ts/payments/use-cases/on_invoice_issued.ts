import type { DomainEvent } from "../../billing/api/contracts.ts";
import { EVENTS } from "../../billing/api/events.generated.ts";
import type { Received } from "../api/contracts.ts";
import { registerListener } from "../api/registry.ts";

// Only the billing API is imported. The raw actor e-mail is never retained.
registerListener((event: DomainEvent, accept: (received: Received) => void): void => {
  if (event.type !== EVENTS.InvoiceIssued) return;
  accept({ invoiceId: event.invoiceId, at: event.at });
});
