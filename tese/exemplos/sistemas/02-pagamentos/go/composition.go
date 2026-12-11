package main

type Runtime struct {
	Bus      *EventBus
	Receipts *MemoryReceipts
	ports    Ports
}

func NewRuntime() *Runtime {
	receipts := &MemoryReceipts{}
	ports := Ports{
		Listener: DeclaredListener{},
		Receipts: receipts,
		Clock:    FixedClock{},
		IDs:      FixedIDs{},
		Hasher:   SHA256Hasher{},
	}
	bus := &EventBus{}
	runtime := &Runtime{Bus: bus, Receipts: receipts, ports: ports}
	bus.Subscribe(func(invoice InvoiceIssued) {
		_, _ = RecordReceived(Schema, EventName, Operation, invoice, ports)
	})
	return runtime
}

func (r *Runtime) Dispatch(schema, event, operation string, invoice InvoiceIssued) (Semantic, *AppError) {
	return RecordReceived(schema, event, operation, invoice, r.ports)
}
