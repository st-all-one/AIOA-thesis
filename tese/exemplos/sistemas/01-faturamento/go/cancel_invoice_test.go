package main

import (
	"os"
	"testing"
)

func TestCancelInvoice(t *testing.T) {
	a := NewAdapter()
	inv, _ := issueInvoice(a)
	discounted, _, err := addDiscount(inv, 10)
	if err != nil {
		t.Fatal(err)
	}
	next, event, err := cancelInvoice(a, discounted)
	if err != nil {
		t.Fatal(err)
	}
	if next.Status != "cancelled" || next.TotalMinor != 22500 {
		t.Fatalf("unexpected invoice: %+v", next)
	}
	if event.Name != "InvoiceCancelled" || event.Schema != "event/1" || event.Order != 2 {
		t.Fatalf("unexpected event: %+v", event)
	}
	if semantic(next).Status != "saved" {
		t.Fatal("status mismatch")
	}
	if _, _, err := cancelInvoice(a, next); err == nil {
		t.Fatal("double cancellation must fail")
	}
	expected, readErr := os.ReadFile("golden/cancel_invoice.json")
	if readErr != nil {
		t.Fatal(readErr)
	}
	if got := render(run("cancel_invoice")); got != string(expected) {
		t.Fatal("snapshot differs from golden")
	}
}

func TestUnmatchedFailsLoud(t *testing.T) {
	out := run("no_such_operation")
	if out.Error == nil || out.Error.Code != "unmatched.operation" {
		t.Fatal("unmatched operation must return structured error")
	}
}
