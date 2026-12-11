package calculouniversal;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

public final class Json {
    private Json() {}

    public static String quote(String text) {
        StringBuilder out = new StringBuilder("\"");
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            switch (c) {
                case '"' -> out.append("\\\"");
                case '\\' -> out.append("\\\\");
                case '\n' -> out.append("\\n");
                case '\r' -> out.append("\\r");
                case '\t' -> out.append("\\t");
                default -> {
                    if (c < ' ') {
                        out.append(String.format("\\u%04x", (int) c));
                    } else {
                        out.append(c);
                    }
                }
            }
        }
        return out.append('"').toString();
    }

    public static String rational(Contract.Rational value) {
        return "{\"n\":" + value.n() + ",\"d\":" + value.d() + "}";
    }

    public static String policy(Contract.Policy policy) {
        return "{\"actorHash\":" + quote(policy.actorHash())
            + ",\"contextLabel\":" + quote(policy.contextLabel())
            + ",\"encoder\":" + quote(policy.encoder())
            + ",\"roundStrategy\":" + quote(policy.roundStrategy())
            + ",\"sealPolicyId\":" + quote(policy.sealPolicyId()) + "}";
    }

    public static String expression(Contract.Expression expression) {
        return "{\"principal\":" + expression.principal()
            + ",\"rate\":" + rational(expression.rate())
            + ",\"time\":" + expression.time() + "}";
    }

    private static String rounding(Contract.Rounding rounding) {
        return "{\"places\":" + rounding.places()
            + ",\"strategy\":" + quote(rounding.strategy()) + "}";
    }

    private static String ast(Contract.Ast ast) {
        return "{\"expression\":" + expression(ast.expression())
            + ",\"policy\":" + policy(ast.policy())
            + ",\"rounding\":" + rounding(ast.rounding())
            + ",\"version\":" + quote(ast.version()) + "}";
    }

    private static String trace(Contract.Trace trace) {
        return "{\"ast\":" + ast(trace.ast())
            + ",\"finalResult\":" + rational(trace.finalResult())
            + ",\"roundStrategy\":" + quote(trace.roundStrategy())
            + ",\"signature\":" + quote(trace.signature()) + "}";
    }

    private static String semantic(Contract.Semantic sem) {
        return "{\"id\":" + quote(sem.id())
            + ",\"name\":" + quote(sem.name())
            + ",\"nature\":" + quote(sem.nature())
            + ",\"value\":" + quote(sem.value())
            + ",\"lang\":" + quote(sem.lang())
            + ",\"status\":" + quote(sem.status())
            + ",\"alternative\":" + quote(sem.alternative()) + "}";
    }

    private static String error(Contract.StructuredError e) {
        return "{\"code\":" + quote(e.code())
            + ",\"hint\":" + quote(e.hint())
            + ",\"message\":" + quote(e.message())
            + ",\"reproduce\":" + quote(e.reproduce())
            + ",\"retryable\":" + e.retryable() + "}";
    }

    public static String projections(Contract.Projections projections) {
        return "{\"json\":" + quote(projections.json())
            + ",\"semantic\":" + semantic(projections.semantic())
            + ",\"summary\":" + quote(projections.summary())
            + ",\"trace\":" + trace(projections.trace()) + "}";
    }

    public static String envelope(Contract.Envelope envelope) {
        String data = envelope.data() == null
            ? "null"
            : "{\"projections\":" + projections(envelope.data().projections()) + "}";
        String error = envelope.error() == null ? "null" : error(envelope.error());
        return "{\"command\":" + quote(envelope.command())
            + ",\"data\":" + data
            + ",\"error\":" + error
            + ",\"success\":" + envelope.success()
            + ",\"warnings\":[]}";
    }

    public static String canonical(String text) {
        Object parsed = parseObject(text);
        @SuppressWarnings("unchecked")
        Map<String, Object> value = (Map<String, Object>) parsed;
        StringBuilder out = new StringBuilder();
        appendCanonical(value, out);
        return out.toString();
    }

    private static void appendCanonical(Object value, StringBuilder out) {
        if (value instanceof Map<?, ?> map) {
            TreeMap<String, Object> sorted = new TreeMap<>();
            for (Map.Entry<?, ?> entry : map.entrySet()) {
                sorted.put((String) entry.getKey(), entry.getValue());
            }
            out.append('{');
            boolean first = true;
            for (Map.Entry<String, Object> entry : sorted.entrySet()) {
                if (!first) out.append(',');
                first = false;
                out.append(quote(entry.getKey())).append(':');
                appendCanonical(entry.getValue(), out);
            }
            out.append('}');
        } else if (value instanceof List<?> list) {
            out.append('[');
            for (int i = 0; i < list.size(); i++) {
                if (i > 0) out.append(',');
                appendCanonical(list.get(i), out);
            }
            out.append(']');
        } else if (value instanceof String s) {
            out.append(quote(s));
        } else {
            out.append(value);
        }
    }

    private static Object parseObject(String text) {
        Parser parser = new Parser(text);
        Object value = parser.value();
        parser.skipWhitespace();
        if (parser.position != text.length()) {
            throw new IllegalArgumentException("json invalido");
        }
        return value;
    }

    private static final class Parser {
        private final String text;
        private int position;

        private Parser(String text) {
            this.text = text;
        }

        private void skipWhitespace() {
            while (position < text.length() && Character.isWhitespace(text.charAt(position))) {
                position++;
            }
        }

        private Object value() {
            skipWhitespace();
            char c = text.charAt(position);
            if (c == '{') return object();
            if (c == '[') return array();
            if (c == '"') return string();
            if (text.startsWith("true", position)) { position += 4; return true; }
            if (text.startsWith("false", position)) { position += 5; return false; }
            if (text.startsWith("null", position)) { position += 4; return null; }
            return number();
        }

        private Map<String, Object> object() {
            Map<String, Object> result = new TreeMap<>();
            position++;
            skipWhitespace();
            if (text.charAt(position) == '}') { position++; return result; }
            while (true) {
                skipWhitespace();
                String key = string();
                skipWhitespace();
                position++;
                result.put(key, value());
                skipWhitespace();
                char c = text.charAt(position++);
                if (c == '}') return result;
            }
        }

        private List<Object> array() {
            List<Object> result = new ArrayList<>();
            position++;
            skipWhitespace();
            if (text.charAt(position) == ']') { position++; return result; }
            while (true) {
                result.add(value());
                skipWhitespace();
                char c = text.charAt(position++);
                if (c == ']') return result;
            }
        }

        private String string() {
            skipWhitespace();
            StringBuilder out = new StringBuilder();
            position++;
            while (text.charAt(position) != '"') {
                char c = text.charAt(position++);
                if (c == '\\') {
                    char escaped = text.charAt(position++);
                    out.append(switch (escaped) {
                        case 'n' -> '\n';
                        case 'r' -> '\r';
                        case 't' -> '\t';
                        default -> escaped;
                    });
                } else {
                    out.append(c);
                }
            }
            position++;
            return out.toString();
        }

        private Object number() {
            int start = position;
            boolean floating = false;
            while (position < text.length()) {
                char c = text.charAt(position);
                if (c == '.' || c == 'e' || c == 'E') floating = true;
                if (!Character.isDigit(c) && c != '-' && c != '+' && !floating) break;
                if (floating && !Character.isDigit(c) && c != '-' && c != '+' && c != '.' && c != 'e' && c != 'E') break;
                position++;
            }
            String token = text.substring(start, position);
            return floating ? (Object) Double.parseDouble(token) : (Object) Long.parseLong(token);
        }
    }
}
