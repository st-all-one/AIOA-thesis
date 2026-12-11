import java.util.ArrayList;
import java.util.List;
import java.util.Map;

final class Projection {
    private Projection() {}

    static StructuredError unmatched(String operation) {
        return new StructuredError(
            "unmatched.operation", "Operação desconhecida.",
            "repo run <verb> --json",
            "Operações válidas: issue_invoice, add_discount, cancel_invoice", false
        );
    }

    static Semantic semantic(Invoice invoice) {
        long reais = invoice.totalMinor() / 100;
        long cents = invoice.totalMinor() % 100;
        String discount = invoice.discountPercent() > 0
            ? ", desconto de " + invoice.discountPercent() + " por cento" : "";
        return new Semantic(
            "billing.invoice", "Nota fiscal " + invoice.id(), "money",
            String.format("R$ %d,%02d", reais, cents), "pt-BR", "saved",
            "duas linhas" + discount + "; total " + reais + " reais"
        );
    }

    static String projection(Invoice invoice) {
        Semantic s = semantic(invoice);
        int count = switch (invoice.status()) {
            case "issued" -> 1;
            case "discounted" -> 2;
            default -> 3;
        };
        List<String> trace = new ArrayList<>();
        for (String op : Contract.OPERATIONS.subList(0, count)) trace.add(Json.str(op));
        List<String> skus = invoice.lines().stream().map(l -> Json.str(l.sku())).toList();
        return Json.pretty(Json.object(List.of(
            Json.f("semantic", Json.object(List.of(
                Json.f("id", Json.str(s.id())), Json.f("name", Json.str(s.name())),
                Json.f("nature", Json.str(s.nature())), Json.f("value", Json.str(s.value())),
                Json.f("lang", Json.str(s.lang())), Json.f("status", Json.str(s.status())),
                Json.f("alternative", Json.str(s.alternative()))
            ), 4)),
            Json.f("json", Json.object(List.of(
                Json.f("id", Json.str(s.id())), Json.f("sku", Json.array(skus, 4)),
                Json.f("totalMinor", Long.toString(invoice.totalMinor())),
                Json.f("status", Json.str(s.status()))
            ), 4)),
            Json.f("summary", Json.str(s.name() + " — " + s.value() + " — salva.")),
            Json.f("trace", Json.array(trace, 4))
        ), 2));
    }

    static String snapshot(Invoice invoice, Event event, String operation) {
        List<String> lines = new ArrayList<>();
        for (Line l : invoice.lines()) {
            lines.add(Json.object(List.of(
                Json.f("sku", Json.str(l.sku())), Json.f("qty", Long.toString(l.qty())),
                Json.f("unitMinor", Long.toString(l.unitMinor()))
            ), 6));
        }
        List<String> listeners = event.listeners().stream().map(Json::str).toList();
        return Json.pretty(Json.object(List.of(
            Json.f("operation", Json.str(operation)),
            Json.f("invoice", Json.object(List.of(
                Json.f("id", Json.str(invoice.id())), Json.f("lines", Json.array(lines, 4)),
                Json.f("subtotalMinor", Long.toString(invoice.subtotalMinor())),
                Json.f("discountPercent", Long.toString(invoice.discountPercent())),
                Json.f("totalMinor", Long.toString(invoice.totalMinor())),
                Json.f("status", Json.str(invoice.status()))
            ), 2)),
            Json.f("event", Json.object(List.of(
                Json.f("name", Json.opt(event.name())), Json.f("schema", Json.opt(event.schema())),
                Json.f("listeners", Json.array(listeners, 4)),
                Json.f("order", Long.toString(event.order()))
            ), 2)),
            Json.f("projections", projection(invoice).stripTrailing())
        ), 0));
    }

    static String errorJson(StructuredError e) {
        return Json.pretty(Json.object(List.of(
            Json.f("code", Json.str(e.errorCode)), Json.f("message", Json.str(e.getMessage())),
            Json.f("reproduce", Json.str(e.reproduce)), Json.f("hint", Json.str(e.hint)),
            Json.f("retryable", e.retryable ? "true" : "false")
        ), 0));
    }
}
