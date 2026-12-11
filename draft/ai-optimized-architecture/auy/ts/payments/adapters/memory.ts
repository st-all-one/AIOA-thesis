import { provideStore } from "../api/registry.ts";
import type { Received } from "../api/contracts.ts";

provideStore(() => {
  const items: Received[] = [];
  return {
    accept(received: Received): void { items.push(received); },
    received(): Received[] { return items.map((item) => ({ ...item })); },
  };
});
