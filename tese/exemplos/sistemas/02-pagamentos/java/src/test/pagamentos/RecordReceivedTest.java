package pagamentos;

import pagamentos.Contract.InvoiceIssued;
import pagamentos.RecordReceived.Decision;
import pagamentos.RecordReceived.Ports;

public final class RecordReceivedTest {
    private static final InvoiceIssued INVOICE = new InvoiceIssued("INV-0001", 22500);

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static Ports ports() {
        return new Ports(
            new Adapter.DeclaredListener(),
            new Adapter.MemoryReceipts(),
            new Adapter.FixedClock(),
            new Adapter.FixedIds(),
            new Adapter.Sha256()
        );
    }

    public static void main(String[] args) {
        Ports p = ports();
        Decision first = RecordReceived.execute(
            Contract.SCHEMA, Contract.EVENT_NAME, Contract.OPERATION, INVOICE, p
        );
        check(!first.failed() && first.semantic().name().equals("Recebimento REC-0001"), "projeção");
        check(!first.failed() && first.semantic().value().equals("R$ 225,00"), "valor");
        check(p.receipts().count() == 1, "um recibo");

        p = ports();
        RecordReceived.execute(Contract.SCHEMA, Contract.EVENT_NAME, Contract.OPERATION, INVOICE, p);
        RecordReceived.execute(Contract.SCHEMA, Contract.EVENT_NAME, Contract.OPERATION, INVOICE, p);
        check(p.receipts().count() == 1, "replay sem duplicação");

        p = ports();
        Decision unknown = RecordReceived.execute(
            "event/unknown", Contract.EVENT_NAME, Contract.OPERATION, INVOICE, p
        );
        check(unknown.failed() && unknown.error().code().equals(Contract.ERROR_CODE), "schema desconhecido");
        check(p.receipts().count() == 0, "sem gravação no erro");

        p = new Ports(
            (schema, event, operation) -> false,
            p.receipts(), p.clock(), p.ids(), p.hasher()
        );
        Decision closed = RecordReceived.execute(
            Contract.SCHEMA, Contract.EVENT_NAME, Contract.OPERATION, INVOICE, p
        );
        check(closed.failed() && closed.error().code().equals(Contract.ERROR_CODE), "listener não declarado");

        Composition runtime = new Composition();
        runtime.bus.publish(INVOICE);
        Contract.Receipt receipt = runtime.receipts.first();
        check(receipt != null, "evento entregue");
        check(
            receipt != null && receipt.eventId().equals(
                "8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571"
            ),
            "id canônico"
        );
        System.out.println("Java: 5 testes, 9 asserções");
    }
}
