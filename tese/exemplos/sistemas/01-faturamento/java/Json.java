import java.util.List;
import java.util.Map;

final class Json {
    private Json() {}

    static String str(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            switch (c) {
                case '"' -> b.append("\\\"");
                case '\\' -> b.append("\\\\");
                case '\n' -> b.append("\\n");
                default -> {
                    if (c < ' ') b.append(String.format("\\u%04x", (int) c));
                    else b.append(c);
                }
            }
        }
        return b.append('"').toString();
    }

    static String opt(String s) { return s.isEmpty() ? "null" : str(s); }

    static String array(List<String> items, int indent) {
        if (items.isEmpty()) return "[]";
        String pad = " ".repeat(indent + 4);
        String close = " ".repeat(indent + 2);
        return "[\n" + String.join(",\n", items.stream().map(s -> pad + s).toList())
            + "\n" + close + "]";
    }

    static String object(List<Map.Entry<String, String>> fields, int indent) {
        if (fields.isEmpty()) return "{}";
        String pad = " ".repeat(indent + 2);
        String close = " ".repeat(indent);
        String body = String.join(",\n", fields.stream()
            .map(e -> pad + str(e.getKey()) + ": " + e.getValue()).toList());
        return "{\n" + body + "\n" + close + "}";
    }

    static Map.Entry<String, String> f(String key, String value) {
        return Map.entry(key, value);
    }

    static String pretty(String value) { return value + "\n"; }
}
