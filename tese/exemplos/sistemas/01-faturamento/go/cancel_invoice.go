package main

func cancelInvoice(a *Adapter, inv Invoice) (Invoice, Event, *StructuredError) {
	if inv.Status == "cancelled" {
		return inv, Event{}, &StructuredError{
			Code: "invoice.conflict", Message: "Nota já cancelada.",
			Reproduce: "repo run cancel_invoice --json",
			Hint:      "Cancele uma nota emitida ou com desconto", Retryable: false,
		}
	}
	inv.Status = "cancelled"
	event := Event{Name: "InvoiceCancelled", Schema: "event/1", Listeners: []string{}, Order: 2}
	a.Publish(event)
	return inv, event, nil
}
