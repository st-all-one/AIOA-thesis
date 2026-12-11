import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { fnv1a32 } from "../billing/api/invoice-doc.ts";
import { fail } from "../billing/api/errors.ts";
export const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));
export const MODULES = ["billing", "payments"] as const;

export interface Manifest {
  id: string;
  token: string;
  path: string;
  relativePath: string;
  fields: Map<string, string>;
  lists: Map<string, string[]>;
  frontLines: string[];
  lines: string[];
}
export function readManifest(id: string): Manifest {
  const relativePath = `${id}/MANIFEST.md`;
  const path = join(ROOT, relativePath);
  const lines = readFileSync(path, "utf8").split(/\r?\n/);
  if (lines[0] !== "---") {
    throw fail("E_SCHEMA", "manifest must start with ---", `repo ctx module=${id}`);
  }
  const end = lines.indexOf("---", 1);
  if (end < 0) {
    throw fail("E_SCHEMA", "manifest is missing its closing ---", `repo ctx module=${id}`);
  }
  const frontLines = lines.slice(1, end);
  const fields = new Map<string, string>();
  const lists = new Map<string, string[]>();
  for (const line of frontLines) {
    const at = line.indexOf(":");
    if (at < 0) continue;
    const key = line.slice(0, at).trim();
    const value = line.slice(at + 1).trim();
    fields.set(key, value);
    lists.set(key, value === "" ? [] : value.split(",").map((item) => item.trim()).filter(Boolean));
  }
  return {
    id: fields.get("id") ?? id,
    token: fields.get("token") ?? "",
    path,
    relativePath,
    fields,
    lists,
    frontLines,
    lines,
  };
}

export function allManifests(): Manifest[] {
  return MODULES.map((id) => readManifest(id));
}

// Canonical input: tokens sorted, then each manifest's own front-matter lines in file order.
export function manifestsHash(): string {
  const sorted = [...allManifests()].sort((a, b) => a.token.localeCompare(b.token));
  let canonical = "";
  for (const manifest of sorted) canonical += `${manifest.token}\n${manifest.frontLines.join("\n")}\n`;
  return fnv1a32(canonical);
}
