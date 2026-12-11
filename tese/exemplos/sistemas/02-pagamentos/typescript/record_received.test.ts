import assert from "node:assert/strict";
import test from "node:test";
import { DeclaredListener, EventBus, FixedClock, FixedIds, MemoryReceipts, Sha256 } from "./adapter.ts";
import { EVENT, OPERATION, SCHEMA, type InvoiceIssued, type Listener } from "./contract.ts";
import { isError, recordReceived, type Ports } from "./record_received.ts";
import { Runtime } from "./composition.ts";

const invoice: InvoiceIssued = { invoice_id: "INV-0001", amountMinor: 22500 };

function ports(): Ports {
  return {
    listener: new DeclaredListener(),
    receipts: new MemoryReceipts(),
    clock: new FixedClock(),
    ids: new FixedIds(),
    hasher: new Sha256(),
  };
}

test("one receipt from matching event", () => {
  const p = ports();
  const value = recordReceived(SCHEMA, EVENT, OPERATION, invoice, p);
  assert.equal(isError(value), false);
  if (!isError(value)) {
    assert.equal(value.name, "Recebimento REC-0001");
    assert.equal(value.value, "R$ 225,00");
  }
  assert.equal(p.receipts.count(), 1);
});

test("replay does not create a second receipt", () => {
  const p = ports();
  recordReceived(SCHEMA, EVENT, OPERATION, invoice, p);
  recordReceived(SCHEMA, EVENT, OPERATION, invoice, p);
  assert.equal(p.receipts.count(), 1);
});

test("unknown schema fails loud", () => {
  const p = ports();
  const value = recordReceived("event/unknown", EVENT, OPERATION, invoice, p);
  assert.equal(isError(value), true);
  if (isError(value)) assert.equal(value.code, "unmatched.error");
  assert.equal(p.receipts.count(), 0);
});

test("undeclared listener fails loud", () => {
  const p = ports();
  const closed: Listener = { accept: () => false };
  const value = recordReceived(SCHEMA, EVENT, OPERATION, invoice, { ...p, listener: closed });
  assert.equal(isError(value), true);
  assert.equal(p.receipts.count(), 0);
});

test("bus delivers a matching event and fixes provenance", () => {
  const runtime = new Runtime();
  runtime.bus.publish(invoice);
  assert.equal(runtime.receipts.count(), 1);
  assert.equal(
    runtime.receipts.first()?.event_id,
    "8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571",
  );
});
