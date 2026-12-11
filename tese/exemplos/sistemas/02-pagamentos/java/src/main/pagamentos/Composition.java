package pagamentos;

import pagamentos.RecordReceived.Ports;

public final class Composition {
    public final Adapter.EventBus bus;
    public final Adapter.MemoryReceipts receipts;
    private final Ports ports;

    public Composition() {
        bus = new Adapter.EventBus();
        receipts = new Adapter.MemoryReceipts();
        ports = new Ports(
            new Adapter.DeclaredListener(),
            receipts,
            new Adapter.FixedClock(),
            new Adapter.FixedIds(),
            new Adapter.Sha256()
        );
        bus.subscribe(invoice -> RecordReceived.execute(
            Contract.SCHEMA, Contract.EVENT_NAME, Contract.OPERATION, invoice, ports
        ));
    }

    public RecordReceived.Decision dispatch(
        String schema,
        String event,
        String operation,
        Contract.InvoiceIssued invoice
    ) {
        return RecordReceived.execute(schema, event, operation, invoice, ports);
    }
}
