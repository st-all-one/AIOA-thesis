import java.util.List;

final class CancelInvoice {
    private CancelInvoice() {}

    static Result cancel(Adapter adapter, Invoice invoice) {
        if ("cancelled".equals(invoice.status())) {
            return new Result(null, null, new StructuredError(
                "invoice.conflict", "Nota já cancelada.",
                "repo run cancel_invoice --json",
                "Cancele uma nota emitida ou com desconto", false
            ));
        }
        Invoice next = new Invoice(
            invoice.id(), invoice.lines(), invoice.subtotalMinor(),
            invoice.discountPercent(), invoice.totalMinor(), "cancelled"
        );
        Event event = new Event("InvoiceCancelled", "event/1", List.of(), 2);
        adapter.publish(event);
        return new Result(next, event, null);
    }
}
