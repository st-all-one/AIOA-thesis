import java.util.List;

final class Contract {
    static final String FIXED_ID = "INV-0001";
    static final String FIXED_CLOCK = "2026-01-01T00:00:00Z";
    static final List<String> OPERATIONS = List.of("issue_invoice", "add_discount", "cancel_invoice");
    private Contract() {}
}

record Line(String sku, long qty, long unitMinor) {}

record Invoice(
    String id,
    List<Line> lines,
    long subtotalMinor,
    long discountPercent,
    long totalMinor,
    String status
) {}

record Event(String name, String schema, List<String> listeners, long order) {}

record Semantic(
    String id,
    String name,
    String nature,
    String value,
    String lang,
    String status,
    String alternative
) {}

final class StructuredError extends RuntimeException {
    final String errorCode;
    final String reproduce;
    final String hint;
    final boolean retryable;

    StructuredError(String errorCode, String message, String reproduce, String hint, boolean retryable) {
        super(message);
        this.errorCode = errorCode;
        this.reproduce = reproduce;
        this.hint = hint;
        this.retryable = retryable;
    }
}
