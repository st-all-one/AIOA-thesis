import java.util.List;

final class AddDiscount {
    private AddDiscount() {}

    static Result add(Invoice invoice, long percent) {
        if (percent < 0 || percent > 100) {
            return new Result(null, null, new StructuredError(
                "invalid.discount", "Desconto fora do intervalo.",
                "repo run add_discount --json", "Informe um percentual entre 0 e 100", false
            ));
        }
        long total = invoice.subtotalMinor() * (100 - percent) / 100;
        Invoice next = new Invoice(
            invoice.id(), invoice.lines(), invoice.subtotalMinor(),
            percent, total, "discounted"
        );
        return new Result(next, new Event("", "", List.of(), 0), null);
    }
}
