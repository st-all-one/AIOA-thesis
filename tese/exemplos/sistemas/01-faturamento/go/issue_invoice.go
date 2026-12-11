package main

func issueInvoice(a *Adapter) (Invoice, Event) {
	lines := []Line{
		{SKU: "A", Qty: 2, UnitMinor: 10000},
		{SKU: "B", Qty: 1, UnitMinor: 5000},
	}
	var subtotal int64
	for _, l := range lines {
		subtotal += l.Qty * l.UnitMinor
	}
	inv := Invoice{
		ID: a.NewID(), Lines: lines, SubtotalMinor: subtotal,
		DiscountPercent: 0, TotalMinor: subtotal, Status: "issued",
	}
	event := Event{
		Name: "InvoiceIssued", Schema: "event/1",
		Listeners: []string{"payments.record_received"}, Order: 1,
	}
	a.Publish(event)
	return inv, event
}
