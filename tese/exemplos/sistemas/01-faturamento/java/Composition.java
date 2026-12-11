final class Composition {
    private Composition() {}

    static String run(String operation) {
        Adapter adapter = new Adapter();
        Result issued = IssueInvoice.issue(adapter);
        if (issued.failed()) return Projection.errorJson(issued.error());

        Result current = issued;
        switch (operation) {
            case "issue_invoice" -> { }
            case "add_discount" -> {
                Result next = AddDiscount.add(current.invoice(), 10);
                if (next.failed()) return Projection.errorJson(next.error());
                current = next;
            }
            case "cancel_invoice" -> {
                Result discounted = AddDiscount.add(current.invoice(), 10);
                if (discounted.failed()) return Projection.errorJson(discounted.error());
                Result next = CancelInvoice.cancel(adapter, discounted.invoice());
                if (next.failed()) return Projection.errorJson(next.error());
                current = next;
            }
            default -> { return Projection.errorJson(Projection.unmatched(operation)); }
        }
        return Projection.snapshot(current.invoice(), current.event(), operation);
    }
}
