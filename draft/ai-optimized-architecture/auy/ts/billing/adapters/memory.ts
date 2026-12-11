// The table name lives only behind this adapter; callers see the Invoices port.
import { provideInvoices } from "../api/registry.ts";
import type { Invoice } from "../api/contracts.ts";

provideInvoices(() => {
  const table = new Map<string, Invoice>();
  return {
    table: "billing.invoices",
    put(invoice: Invoice): void { table.set(invoice.id, invoice); },
    get(id: string): Invoice | undefined { return table.get(id); },
    all(): Invoice[] { return [...table.values()]; },
  };
});
