// Wiring slots: side-effect modules register here; only api/ exports.
import type { Clock, EventBus, IdGen, Invoices, Invoicing, Telemetry } from "./contracts.ts";
import { fail } from "./errors.ts";
import type { OpContext } from "./operations.ts";

export interface Adapters {
  clock: Clock;
  idGen: IdGen;
  invoices: Invoices;
  bus: EventBus;
  telemetry: Telemetry;
}

export interface App {
  ports: OpContext;
  invoicing: Invoicing;
  bus: EventBus;
}

const providers: Partial<{ [K in keyof Adapters]: () => Adapters[K] }> = {};
let appFactory: (() => App) | undefined;

export function provideClock(factory: () => Clock): void { providers.clock = factory; }
export function provideIdGen(factory: () => IdGen): void { providers.idGen = factory; }
export function provideInvoices(factory: () => Invoices): void { providers.invoices = factory; }
export function provideBus(factory: () => EventBus): void { providers.bus = factory; }
export function provideTelemetry(factory: () => Telemetry): void { providers.telemetry = factory; }

export function makeAdapters(): Adapters {
  if (!providers.clock || !providers.idGen || !providers.invoices || !providers.bus || !providers.telemetry) {
    throw fail("E_INTERNAL", "an adapter provider is missing", "repo verify module=billing");
  }
  return {
    clock: providers.clock(),
    idGen: providers.idGen(),
    invoices: providers.invoices(),
    bus: providers.bus(),
    telemetry: providers.telemetry(),
  };
}

export function registerApp(factory: () => App): void { appFactory = factory; }

export function createApp(): App {
  if (!appFactory) throw fail("E_INTERNAL", "composition root was not loaded", "repo verify module=billing");
  return appFactory();
}
