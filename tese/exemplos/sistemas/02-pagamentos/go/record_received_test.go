package main

import "testing"

var invoice = InvoiceIssued{InvoiceID: "INV-0001", AmountMinor: 22500}

func testPorts() Ports {
	return Ports{
		Listener: DeclaredListener{},
		Receipts: &MemoryReceipts{},
		Clock:    FixedClock{},
		IDs:      FixedIDs{},
		Hasher:   SHA256Hasher{},
	}
}

func TestOneReceipt(t *testing.T) {
	ports := testPorts()
	value, err := RecordReceived(Schema, EventName, Operation, invoice, ports)
	if err != nil {
		t.Fatal(err)
	}
	if value.Name != "Recebimento REC-0001" || value.Value != "R$ 225,00" {
		t.Fatalf("unexpected projection: %+v", value)
	}
	if ports.Receipts.Count() != 1 {
		t.Fatalf("expected 1 receipt, got %d", ports.Receipts.Count())
	}
}

func TestReplayDoesNotDuplicate(t *testing.T) {
	ports := testPorts()
	for range 2 {
		if _, err := RecordReceived(Schema, EventName, Operation, invoice, ports); err != nil {
			t.Fatal(err)
		}
	}
	if ports.Receipts.Count() != 1 {
		t.Fatalf("expected 1 receipt, got %d", ports.Receipts.Count())
	}
}

func TestUnknownSchemaFailsLoud(t *testing.T) {
	ports := testPorts()
	_, err := RecordReceived("event/unknown", EventName, Operation, invoice, ports)
	if err == nil || err.Code != ErrorCode {
		t.Fatalf("expected unmatched.error, got %+v", err)
	}
	if ports.Receipts.Count() != 0 {
		t.Fatal("unknown schema wrote a receipt")
	}
}

type closedListener struct{}

func (closedListener) Accept(string, string, string) bool { return false }

func TestUndeclaredListenerFailsLoud(t *testing.T) {
	ports := testPorts()
	ports.Listener = closedListener{}
	_, err := RecordReceived(Schema, EventName, Operation, invoice, ports)
	if err == nil || err.Code != ErrorCode {
		t.Fatalf("expected unmatched.error, got %+v", err)
	}
}

func TestBusDeliversMatchingEvent(t *testing.T) {
	runtime := NewRuntime()
	runtime.Bus.Publish(invoice)
	receipt, ok := runtime.Receipts.First()
	if !ok || receipt.EventID != "8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571" {
		t.Fatalf("missing or wrongly identified receipt: %+v", receipt)
	}
}
