import { EVENT, OPERATION, SCHEMA, eventId, type InvoiceIssued } from "./contract.ts";
import { Sha256 } from "./adapter.ts";
import { Runtime, isFailure } from "./composition.ts";

const invoice: InvoiceIssued = { invoice_id: "INV-0001", amountMinor: 22500 };
const args = process.argv.slice(2);
const command = args[0] ?? "";

function envelope(command: string, data: object, error: object | null, success: boolean) {
  return JSON.stringify({ success, command, data, error, warnings: [] });
}

function emit(value: string): number {
  process.stdout.write(`${value}\n`);
  return 0;
}

const runtime = new Runtime();
switch (command) {
  case "run": {
    if (args[1] === "replay") {
      for (let i = 0; i < 3; i += 1) runtime.dispatch(SCHEMA, EVENT, OPERATION, invoice);
      const value = runtime.dispatch(SCHEMA, EVENT, OPERATION, invoice);
      if (isFailure(value)) process.exit(8);
      process.exit(emit(envelope("run", { semantic: value, receipt_count: runtime.receipts.count() }, null, true)));
    }
    if (args[1] === "unmatched") {
      const value = runtime.dispatch("event/unknown", EVENT, OPERATION, invoice);
      process.exit(emit(envelope("run", {}, isFailure(value) ? value : runtime.unmatched(), false)));
    }
    const value = runtime.dispatch(SCHEMA, EVENT, OPERATION, invoice);
    if (isFailure(value)) process.exit(8);
    process.exit(emit(envelope("run", { semantic: value }, null, true)));
  }
  case "golden": {
    process.exit(emit(envelope("golden", {
      receipt: {
        id: "REC-0001",
        event_id: eventId(
          '{"amountMinor":22500,"emitter":"faturamento","event":"InvoiceIssued","invoice_id":"INV-0001","operation":{"id":"record_received"},"schema":"event/1"}',
          new Sha256(),
        ),
        invoice_id: "INV-0001",
        amountMinor: 22500,
      },
      actor_hash: "94bcaaa4",
      schema_projection: SCHEMA,
      event_projection: EVENT,
    }, null, true)));
  }
  default:
    process.stderr.write(`pagamentos: unsupported command: ${command}\n`);
    process.exit(2);
}
