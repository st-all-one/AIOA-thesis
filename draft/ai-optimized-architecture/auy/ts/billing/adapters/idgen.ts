// Per-instance sequence: deterministic ids without a global counter.
import { provideIdGen } from "../api/registry.ts";

provideIdGen(() => {
  let sequence = 0;
  return {
    next: () => {
      sequence += 1;
      return `INV-${String(sequence).padStart(4, "0")}`;
    },
  };
});
