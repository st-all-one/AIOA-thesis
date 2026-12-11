import java.nio.file.Files;
import java.nio.file.Path;

final class IssueInvoiceTest {
    private IssueInvoiceTest() {}

    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    public static void main(String[] args) throws Exception {
        Adapter adapter = new Adapter();
        Result result = IssueInvoice.issue(adapter);
        check(!result.failed(), "issue must succeed");
        Invoice invoice = result.invoice();
        Event event = result.event();
        check("INV-0001".equals(invoice.id()), "id");
        check(invoice.subtotalMinor() == 25000, "subtotal");
        check(invoice.totalMinor() == 25000, "total");
        check("InvoiceIssued".equals(event.name()), "event");
        check("event/1".equals(event.schema()), "schema");
        check(event.listeners().equals(java.util.List.of("payments.record_received")), "listeners");
        check(event.order() == 1, "order");
        check(Contract.FIXED_CLOCK.equals(adapter.clock), "clock");
        Semantic s = Projection.semantic(invoice);
        check("R$ 250,00".equals(s.value()), "value");
        check("duas linhas; total 250 reais".equals(s.alternative()), "alternative");
        String golden = Files.readString(Path.of("golden/issue_invoice.json"));
        check(golden.equals(Composition.run("issue_invoice")), "golden");
        System.out.println("ok issue_invoice");
    }
}
