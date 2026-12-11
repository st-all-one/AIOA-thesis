import { provideBus } from "../api/registry.ts";
import type { DomainEvent } from "../api/contracts.ts";

// Order is array order: replay and projections never depend on listener scheduling.
provideBus(() => {
  const events: DomainEvent[] = [];
  const handlers: Array<(event: DomainEvent) => void> = [];
  return {
    publish(event: DomainEvent): void {
      events.push(event);
      for (const handler of handlers) handler(event);
    },
    subscribe(handler: (event: DomainEvent) => void): void { handlers.push(handler); },
    snapshot(): readonly DomainEvent[] { return [...events]; },
  };
});
