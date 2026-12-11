import { provideClock } from "../api/registry.ts";

provideClock(() => ({ now: () => "2026-01-02T03:04:05Z" }));
