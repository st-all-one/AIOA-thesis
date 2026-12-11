package main

import (
	"os"
	"testing"
)

func TestIssueInvoice(t *testing.T) {
	a := NewAdapter()
	inv, event := issueInvoice(a)
	if inv.ID != "INV-0001" || inv.SubtotalMinor != 25000 || inv.TotalMinor != 25000 {
		t.Fatalf("unexpected invoice: %+v", inv)
	}
	if event.Name != "InvoiceIssued" || event.Schema != "event/1" || event.Order != 1 {
		t.Fatalf("unexpected event: %+v", event)
	}
	if len(event.Listeners) != 1 || event.Listeners[0] != "payments.record_received" {
		t.Fatalf("unexpected listeners: %+v", event.Listeners)
	}
	if a.clock != FixedClock {
		t.Fatal("clock not injected")
	}
	s := semantic(inv)
	if s.Value != "R$ 250,00" || s.Alternative != "duas linhas; total 250 reais" {
		t.Fatalf("unexpected semantic: %+v", s)
	}
	expected, readErr := os.ReadFile("golden/issue_invoice.json")
	if readErr != nil {
		t.Fatal(readErr)
	}
	if got := render(run("issue_invoice")); got != string(expected) {
		t.Fatal("snapshot differs from golden")
	}
}
