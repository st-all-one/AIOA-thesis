package pagamentos;

import pagamentos.Contract.InvoiceIssued;
import pagamentos.RecordReceived.Decision;

public final class Main {
    private Main() {}

    private static final InvoiceIssued INVOICE = new InvoiceIssued("INV-0001", 22500);

    private static String escape(String value) {
        return value.replace("\\", "\\\\")
            .replace("\"", "\\\"")
            .replace("\n", "\\n")
            .replace("\r", "\\r")
            .replace("\t", "\\t");
    }

    private static String quote(String value) {
        return "\"" + escape(value) + "\"";
    }

    private static String semanticJson(Contract.Semantic value) {
        return "{\"id\":" + quote(value.id())
            + ",\"name\":" + quote(value.name())
            + ",\"nature\":" + quote(value.nature())
            + ",\"value\":" + quote(value.value())
            + ",\"lang\":" + quote(value.lang())
            + ",\"status\":" + quote(value.status())
            + ",\"alternative\":" + quote(value.alternative()) + "}";
    }

    private static String errorJson(Contract.AppError error) {
        return "{\"code\":" + quote(error.code())
            + ",\"message\":" + quote(error.message())
            + ",\"reproduce\":" + quote(error.reproduce())
            + ",\"hint\":" + quote(error.hint())
            + ",\"retryable\":" + error.retryable() + "}";
    }

    private static String envelope(String command, String data, String error, boolean success) {
        return "{\"success\":" + success
            + ",\"command\":" + quote(command)
            + ",\"data\":" + data
            + ",\"error\":" + error
            + ",\"warnings\":[]}";
    }

    public static void main(String[] args) {
        String command = args.length == 0 ? "" : args[0];
        Composition runtime = new Composition();
        switch (command) {
            case "run" -> {
                String verb = args.length > 1 ? args[1] : "";
                if (verb.equals("replay")) {
                    for (int i = 0; i < 3; i++) {
                        runtime.dispatch(Contract.SCHEMA, Contract.EVENT_NAME, Contract.OPERATION, INVOICE);
                    }
                }
                String schema = verb.equals("unmatched") ? "event/unknown" : Contract.SCHEMA;
                Decision decision = runtime.dispatch(schema, Contract.EVENT_NAME, Contract.OPERATION, INVOICE);
                if (decision.failed()) {
                    System.out.println(envelope("run", "{}", errorJson(decision.error()), false));
                    return;
                }
                String data = "{\"semantic\":" + semanticJson(decision.semantic()) + "}";
                if (verb.equals("replay")) {
                    data = "{\"semantic\":" + semanticJson(decision.semantic())
                        + ",\"receipt_count\":" + runtime.receipts.count() + "}";
                }
                System.out.println(envelope("run", data, "null", true));
            }
            case "golden" -> {
                String eventId = new Adapter.Sha256().digest(RecordReceived.CANONICAL_INVOICE);
                String data = "{\"input\":{"
                    + "\"schema\":" + quote(Contract.SCHEMA)
                    + ",\"operation\":{\"id\":" + quote(Contract.OPERATION) + "}"
                    + ",\"event\":" + quote(Contract.EVENT_NAME)
                    + ",\"emitter\":\"faturamento\""
                    + ",\"invoice_id\":\"INV-0001\""
                    + ",\"amountMinor\":22500"
                    + ",\"event_id\":" + quote(eventId) + "}"
                    + ",\"receipt\":{\"id\":\"REC-0001\",\"event_id\":" + quote(eventId)
                    + ",\"invoice_id\":\"INV-0001\",\"amountMinor\":22500}"
                    + ",\"actor_hash\":\"94bcaaa4\"}";
                System.out.println(envelope("golden", data, "null", true));
            }
            default -> {
                System.err.println("pagamentos: unsupported command: " + command);
                System.exit(2);
            }
        }
    }
}
