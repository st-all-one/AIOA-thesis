import { readManifest } from "./manifest.ts";

// read_first is capped at three entries so a cold agent spends few tokens;
// --full trades those tokens for completeness and says what was dropped.
export function ctxData(module: string, full: boolean): Record<string, unknown> {
  const manifest = readManifest(module);
  const all = manifest.lists.get("read_first") ?? [];
  const readFirst = full ? all : all.slice(0, 3);
  const dropped = full ? [] : all.slice(3).map((path, index) => ({
    path,
    reason: `default limit=3; position=${index + 4}; use --full`,
  }));
  return {
    module: manifest.id,
    token: manifest.token,
    read_first: readFirst,
    dropped,
    reason: full ? "full: every read_first entry is included" : "default limit=3: remaining entries dropped; use --full",
    contracts: manifest.lists.get("public.contracts") ?? [],
    invariants: manifest.lists.get("invariants") ?? [],
    verify: `repo verify module=${module}`,
  };
}
