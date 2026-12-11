// The only place that knows concrete adapters and use cases. It exports nothing.
import "./adapters/clock.ts";
import "./adapters/idgen.ts";
import "./adapters/memory.ts";
import "./adapters/event-bus.ts";
import "./adapters/telemetry.ts";
import "./use-cases/issue_invoice.ts";
import "./use-cases/cancel_invoice.ts";
import "./use-cases/add_discount.ts";
import "./projections.ts";

import type { Invoice, Invoicing } from "./api/contracts.ts";
import { dispatch } from "./api/operations.ts";
import { makeAdapters, registerApp } from "./api/registry.ts";

registerApp(() => {
  const ports = makeAdapters();
  const invoicing: Invoicing = {
    issue: (input) => dispatch("issue_invoice", ports, input) as Invoice,
    cancel: (input) => dispatch("cancel_invoice", ports, input) as Invoice,
    addDiscount: (input) => dispatch("add_discount", ports, input) as Invoice,
  };
  return { ports, invoicing, bus: ports.bus };
});
