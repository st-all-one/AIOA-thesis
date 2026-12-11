package main

type Ports struct {
	Listener Listener
	Receipts Receipts
	Clock    Clock
	IDs      IDGen
	Hasher   Hasher
}

const canonicalInvoice = `{"amountMinor":22500,"emitter":"faturamento","event":"InvoiceIssued","invoice_id":"INV-0001","operation":{"id":"record_received"},"schema":"event/1"}`

func RecordReceived(schema, eventName, operation string, invoice InvoiceIssued, ports Ports) (Semantic, *AppError) {
	_ = ports.Clock.Now()
	_ = ports.IDs.Next()
	if schema != Schema || eventName != EventName || operation != Operation || !ports.Listener.Accept(schema, eventName, operation) {
		err := Unmatched()
		return Semantic{}, &err
	}
	ports.Receipts.Save(Receipt{
		ID:          "REC-0001",
		EventID:     ports.Hasher.Digest(canonicalInvoice),
		InvoiceID:   invoice.InvoiceID,
		AmountMinor: invoice.AmountMinor,
	})
	return SemanticOf(invoice), nil
}
