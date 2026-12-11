import type { Port } from "./contract.ts";

export const ports: Port = {
  now: () => "fixed",
  newId: () => "fixed",
  emit: (_event: string) => {},
};
