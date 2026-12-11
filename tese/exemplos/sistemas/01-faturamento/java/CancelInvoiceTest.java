import java.nio.file.Files;
import java.nio.file.Path;

final class CancelInvoiceTest {
    private CancelInvoiceTest() {}

    public static void main(String[] args) throws Exception {
        Adapter adapter = new Adapter();
        Result issued = IssueInvoice.issue(adapter);
        Result discounted = AddDiscount.add(issued.invoice(), 10);
        Result result = CancelInvoice.cancel(adapter, discounted.invoice());
        IssueInvoiceTest.check(!result.failed(), "cancel must succeed");
        Invoice next = result.invoice();
        IssueInvoiceTest.check("cancelled".equals(next.status()), "status");
        IssueInvoiceTest.check(next.totalMinor() == 22500, "total preserved");
        IssueInvoiceTest.check("InvoiceCancelled".equals(result.event().name()), "event");
        IssueInvoiceTest.check("event/1".equals(result.event().schema()), "schema");
        IssueInvoiceTest.check(result.event().order() == 2, "order");
        IssueInvoiceTest.check("saved".equals(Projection.semantic(next).status()), "semantic status");
        IssueInvoiceTest.check(CancelInvoice.cancel(adapter, next).failed(), "double cancel");
        String golden = Files.readString(Path.of("golden/cancel_invoice.json"));
        IssueInvoiceTest.check(golden.equals(Composition.run("cancel_invoice")), "golden");
        IssueInvoiceTest.check(
            Projection.unmatched("x").errorCode.equals("unmatched.operation"), "unmatched"
        );
        System.out.println("ok cancel_invoice");
    }
}
