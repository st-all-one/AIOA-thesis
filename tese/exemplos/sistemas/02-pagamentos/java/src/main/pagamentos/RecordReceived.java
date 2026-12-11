package pagamentos;

import pagamentos.Contract.AppError;
import pagamentos.Contract.Clock;
import pagamentos.Contract.Hasher;
import pagamentos.Contract.IdGen;
import pagamentos.Contract.InvoiceIssued;
import pagamentos.Contract.Listener;
import pagamentos.Contract.Receipt;
import pagamentos.Contract.Receipts;
import pagamentos.Contract.Semantic;

public final class RecordReceived {
    private RecordReceived() {}

    public record Ports(Listener listener, Receipts receipts, Clock clock, IdGen ids, Hasher hasher) {}

    public static final String CANONICAL_INVOICE =
        "{\"amountMinor\":22500,\"emitter\":\"faturamento\",\"event\":\"InvoiceIssued\","
        + "\"invoice_id\":\"INV-0001\",\"operation\":{\"id\":\"record_received\"},\"schema\":\"event/1\"}";

    public record Decision(Semantic semantic, AppError error) {
        public boolean failed() {
            return error != null;
        }
    }

    public static Decision execute(
        String schema,
        String eventName,
        String operation,
        InvoiceIssued invoice,
        Ports ports
    ) {
        ports.clock().now();
        ports.ids().next();
        if (!schema.equals(Contract.SCHEMA)
                || !eventName.equals(Contract.EVENT_NAME)
                || !operation.equals(Contract.OPERATION)
                || !ports.listener().accept(schema, eventName, operation)) {
            return new Decision(null, Contract.unmatched());
        }
        ports.receipts().save(new Receipt(
            "REC-0001",
            ports.hasher().digest(CANONICAL_INVOICE),
            invoice.invoiceId(),
            invoice.amountMinor()
        ));
        return new Decision(Contract.semanticOf(invoice), null);
    }
}
