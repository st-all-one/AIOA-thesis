import java.nio.file.Files;
import java.nio.file.Path;

final class AddDiscountTest {
    private AddDiscountTest() {}

    public static void main(String[] args) throws Exception {
        Adapter adapter = new Adapter();
        Result issued = IssueInvoice.issue(adapter);
        Result result = AddDiscount.add(issued.invoice(), 10);
        IssueInvoiceTest.check(!result.failed(), "discount must succeed");
        Invoice next = result.invoice();
        IssueInvoiceTest.check(next.totalMinor() == 22500, "total");
        IssueInvoiceTest.check(next.discountPercent() == 10, "percent");
        IssueInvoiceTest.check("discounted".equals(next.status()), "status");
        IssueInvoiceTest.check(result.event().order() == 0, "no event");
        IssueInvoiceTest.check("R$ 225,00".equals(Projection.semantic(next).value()), "value");
        IssueInvoiceTest.check(AddDiscount.add(issued.invoice(), 101).failed(), "range");
        String golden = Files.readString(Path.of("golden/add_discount.json"));
        IssueInvoiceTest.check(golden.equals(Composition.run("add_discount")), "golden");
        System.out.println("ok add_discount");
    }
}
