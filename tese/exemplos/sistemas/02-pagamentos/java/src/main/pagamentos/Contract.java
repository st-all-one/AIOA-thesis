package pagamentos;

public final class Contract {
    private Contract() {}

    public static final String SCHEMA = "event/1";
    public static final String EVENT_NAME = "InvoiceIssued";
    public static final String OPERATION = "record_received";
    public static final String ERROR_CODE = "unmatched.error";

    public record InvoiceIssued(String invoiceId, int amountMinor) {}

    public record Semantic(
        String id,
        String name,
        String nature,
        String value,
        String lang,
        String status,
        String alternative
    ) {}

    public record Receipt(
        String id,
        String eventId,
        String invoiceId,
        int amountMinor
    ) {}

    public interface Receipts {
        boolean save(Receipt receipt);
        int count();
        Receipt first();
    }

    public interface Clock {
        String now();
    }

    public interface IdGen {
        String next();
    }

    public interface Listener {
        boolean accept(String schema, String event, String operation);
    }

    public interface Hasher {
        String digest(String canonical);
    }

    public record AppError(
        String code,
        String message,
        String reproduce,
        String hint,
        boolean retryable
    ) {}

    public static AppError unmatched() {
        return new AppError(
            ERROR_CODE,
            "Evento sem correspondência.",
            "pagamentos run record_received --json",
            "Opções: schema event/1, evento InvoiceIssued, listener record_received",
            false
        );
    }

    public static Semantic semanticOf(InvoiceIssued invoice) {
        int reais = invoice.amountMinor() / 100;
        int cents = invoice.amountMinor() % 100;
        return new Semantic(
            "payments.receipt",
            "Recebimento REC-0001",
            "money",
            String.format("R$ %d,%02d", reais, cents),
            "pt-BR",
            "saved",
            "recebimento da nota " + invoice.invoiceId() + ", sem dados de pagador"
        );
    }
}
