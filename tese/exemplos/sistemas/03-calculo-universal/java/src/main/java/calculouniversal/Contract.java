package calculouniversal;

import java.util.List;

public final class Contract {
    public static final String SYSTEM = "calculo-universal";
    public static final List<String> OPERATIONS = List.of("commit", "hydrate");
    public static final List<String> ROUND_STRATEGIES = List.of("NBR5891");
    public static final String SEAL_POLICY_ID = "policy.calculo.v1";
    public static final String ENCODER = "HEX";
    public static final String ROUND_STRATEGY = "NBR5891";
    public static final String CONTEXT_LABEL = "financial";
    public static final String ACTOR_HASH = "a7f3c9";

    private Contract() {}

    public record Rational(long n, long d) {}

    public record Policy(
        String sealPolicyId, String encoder, String roundStrategy,
        String contextLabel, String actorHash
    ) {}

    public record Expression(long principal, Rational rate, int time) {}

    public record Rounding(String strategy, int places) {}

    public record Ast(
        String version, Expression expression, Policy policy, Rounding rounding
    ) {}

    public record Semantic(
        String id, String name, String nature, String value,
        String lang, String status, String alternative
    ) {}

    public record Trace(
        Ast ast, Rational finalResult, String roundStrategy, String signature
    ) {}

    public record Projections(
        Semantic semantic, String json, String summary, Trace trace
    ) {}

    public record ProjectionData(Projections projections) {}

    public record StructuredError(
        String code, String message, String reproduce, String hint, boolean retryable
    ) {}

    public record Envelope(
        boolean success, String command, ProjectionData data,
        StructuredError error, List<String> warnings
    ) {}

    public interface Port {
        String now();
        String newId();
        void emit(String event);
    }
}
