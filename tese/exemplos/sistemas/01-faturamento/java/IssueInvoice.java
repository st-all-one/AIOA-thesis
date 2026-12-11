import java.util.List;

final class IssueInvoice {
    private IssueInvoice() {}

    static Result issue(Adapter adapter) {
        List<Line> lines = List.of(
            new Line("A", 2, 10000), new Line("B", 1, 5000)
        );
        long subtotal = lines.stream().mapToLong(l -> l.qty() * l.unitMinor()).sum();
        Invoice invoice = new Invoice(
            adapter.newId(), lines, subtotal, 0, subtotal, "issued"
        );
        Event event = new Event(
            "InvoiceIssued", "event/1", List.of("payments.record_received"), 1
        );
        adapter.publish(event);
        return new Result(invoice, event, null);
    }
}

record Result(Invoice invoice, Event event, StructuredError error) {
    boolean failed() { return error != null; }
}
