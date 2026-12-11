import { execute } from "./tools/commands.ts";

// stdout carries exactly one JSON envelope; stderr is reserved for logs.
process.stdout.on("error", (event: NodeJS.ErrnoException) => {
  if (event.code === "EPIPE") process.exit(0);
});

// --json é aceito em qualquer posição: o envelope é a forma canônica de saída.
const argv = process.argv.slice(2).filter((token) => token !== "--json");
const result = execute(argv);
process.stdout.write(`${JSON.stringify(result.envelope)}\n`);
process.exitCode = result.exitCode;
