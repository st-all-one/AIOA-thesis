import { ports } from "./adapter.ts";
import type { Port } from "./contract.ts";

export function usePorts(): Port {
  return ports;
}
