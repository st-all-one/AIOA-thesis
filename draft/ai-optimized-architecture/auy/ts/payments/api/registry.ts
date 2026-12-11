import type { EventBus } from "../../billing/api/contracts.ts";
import { fail } from "../../billing/api/errors.ts";
import type { Listener, Payments, PaymentsStore } from "./contracts.ts";

let listener: Listener | undefined;
let storeFactory: (() => PaymentsStore) | undefined;
let wireFactory: ((bus: EventBus) => Payments) | undefined;

export function registerListener(value: Listener): void { listener = value; }
export function provideStore(factory: () => PaymentsStore): void { storeFactory = factory; }
export function registerWire(factory: (bus: EventBus) => Payments): void { wireFactory = factory; }

export function newStore(): PaymentsStore {
  if (!storeFactory) throw fail("E_INTERNAL", "payments store provider missing", "repo verify module=payments");
  return storeFactory();
}

export function activeListener(): Listener {
  if (!listener) throw fail("E_INTERNAL", "payments listener missing", "repo verify module=payments");
  return listener;
}

export function wirePayments(bus: EventBus): Payments {
  if (!wireFactory) {
    throw fail("E_INTERNAL", "payments composition root was not loaded", "repo verify module=payments");
  }
  return wireFactory(bus);
}
