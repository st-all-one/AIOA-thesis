import { AST, POLICY, ok, projections, unmatched, meta } from "./commit.ts";
import { hydrate } from "./hydrate.ts";
import type { Envelope } from "./contract.ts";

export function dispatch(verb: string, input: string): Envelope {
  if (verb === "commit") {
    const data = projections(AST);
    return data ? ok("commit", data) : unmatched();
  }
  if (verb === "hydrate") return hydrate(input, POLICY);
  return unmatched();
}

function main(): void {
  const verb = process.argv[2] ?? "";
  const input = verb === "hydrate" ? readStdin() : "";
  const envelope = dispatch(verb, input);
  process.stdout.write(`${JSON.stringify(envelope, (_, value) =>
    typeof value === "bigint" ? value.toString() : value, null, 2)}\n`);
  if (!envelope.success) process.exit(2);
}

function readStdin(): string {
  try { return require("node:fs").readFileSync(0, "utf8"); }
  catch { return "{}"; }
}

if (process.argv[1]?.endsWith("cli.ts")) main();
void meta;
