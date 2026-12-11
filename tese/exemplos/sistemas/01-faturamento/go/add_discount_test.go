package main

import (
	"os"
	"testing"
)

func TestAddDiscount(t *testing.T) {
	a := NewAdapter()
	inv, _ := issueInvoice(a)
	next, event, err := addDiscount(inv, 10)
	if err != nil {
		t.Fatal(err)
	}
	if next.TotalMinor != 22500 || next.DiscountPercent != 10 || next.Status != "discounted" {
		t.Fatalf("unexpected invoice: %+v", next)
	}
	if event.Order != 0 {
		t.Fatal("no event expected for discount")
	}
	if semantic(next).Value != "R$ 225,00" {
		t.Fatal("value mismatch")
	}
	if _, _, err := addDiscount(inv, 101); err == nil {
		t.Fatal("out of range discount must fail")
	}
	expected, readErr := os.ReadFile("golden/add_discount.json")
	if readErr != nil {
		t.Fatal(readErr)
	}
	if got := render(run("add_discount")); got != string(expected) {
		t.Fatal("snapshot differs from golden")
	}
}
