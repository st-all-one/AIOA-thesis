// Side-effect root: subscribes the registered listener to a bus handed in by the caller.
import "./adapters/memory.ts";
import "./use-cases/on_invoice_issued.ts";

import type { EventBus } from "../billing/api/contracts.ts";
import type { Payments } from "./api/contracts.ts";
import { activeListener, newStore, registerWire } from "./api/registry.ts";

registerWire((bus: EventBus): Payments => {
  const store = newStore();
  const listener = activeListener();
  bus.subscribe((event) => listener(event, (received) => store.accept(received)));
  return store;
});
