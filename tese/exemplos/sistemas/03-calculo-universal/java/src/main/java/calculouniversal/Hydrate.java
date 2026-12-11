package calculouniversal;

public final class Hydrate {
    private Hydrate() {}

    public static Contract.Envelope failure(
        String code, String message, String reproduce, String hint
    ) {
        return new Contract.Envelope(
            false, "hydrate", null,
            new Contract.StructuredError(code, message, reproduce, hint, false),
            java.util.List.of()
        );
    }

    public static Contract.Envelope policyMismatch() {
        return failure(
            "policy.mismatch", "Politica selada divergente.",
            "repo run hydrate --json", "Use a politica selada do traco."
        );
    }

    public static String field(String json, String name) {
        String needle = "\"" + name + "\":";
        int from = 0;
        while (true) {
            int index = json.indexOf(needle, from);
            if (index < 0) return null;
            String rest = json.substring(index + needle.length());
            int start = rest.indexOf('"');
            if (start < 0) {
                from = index + needle.length();
                continue;
            }
            String value = rest.substring(start + 1);
            int end = value.indexOf('"');
            if (end >= 0) return value.substring(0, end);
            from = index + needle.length();
        }
    }

    public static Long integerField(String json, String name) {
        String needle = "\"" + name + "\":";
        int index = json.indexOf(needle);
        if (index < 0) return null;
        String rest = json.substring(index + needle.length()).trim();
        int end = 0;
        while (end < rest.length() && (Character.isDigit(rest.charAt(end)) || rest.charAt(end) == '-')) {
            end++;
        }
        if (end == 0) return null;
        try {
            return Long.parseLong(rest.substring(0, end));
        } catch (NumberFormatException e) {
            return null;
        }
    }

    public static Contract.Policy tracePolicy(String json) {
        String sealPolicyId = field(json, "sealPolicyId");
        String encoder = field(json, "encoder");
        String roundStrategy = field(json, "roundStrategy");
        String contextLabel = field(json, "contextLabel");
        String actorHash = field(json, "actorHash");
        if (sealPolicyId == null || encoder == null || roundStrategy == null
            || contextLabel == null || actorHash == null) {
            return null;
        }
        return new Contract.Policy(sealPolicyId, encoder, roundStrategy, contextLabel, actorHash);
    }

    public static boolean policiesEqual(Contract.Policy a, Contract.Policy b) {
        return a.sealPolicyId().equals(b.sealPolicyId()) && a.encoder().equals(b.encoder())
            && a.roundStrategy().equals(b.roundStrategy()) && a.contextLabel().equals(b.contextLabel())
            && a.actorHash().equals(b.actorHash());
    }

    public static Contract.Ast traceAst(String json, Contract.Policy policy) {
        Long principal = integerField(json, "principal");
        Long n = integerField(json, "n");
        Long d = integerField(json, "d");
        Long time = integerField(json, "time");
        String strategy = field(json, "strategy");
        Long places = integerField(json, "places");
        String version = field(json, "version");
        if (principal == null || n == null || d == null || time == null
            || strategy == null || places == null || d == 0 || time < 0) {
            return null;
        }
        if (!Commit.AST.version().equals(version) || !policy.roundStrategy().equals(strategy)) {
            return null;
        }
        return new Contract.Ast(
            Commit.AST.version(),
            new Contract.Expression(principal, new Contract.Rational(n, d), time.intValue()),
            policy,
            new Contract.Rounding(strategy, places.intValue())
        );
    }

    public static Contract.Envelope hydrate(String json, Contract.Policy ctx) {
        String strategy = field(json, "roundStrategy");
        if (strategy == null) {
            return failure(
                "schema.invalid", "Traco sem estrategia de arredondamento.",
                "repo run hydrate --json", "Reemita o traco com roundStrategy explicito."
            );
        }
        if (!Commit.strategyAllowed(strategy)) {
            return failure(
                "schema.invalid", "Estrategia de arredondamento nao reconhecida.",
                "repo run hydrate --json", "Use NBR5891."
            );
        }
        if (!Commit.AST.version().equals(field(json, "version"))
            || !Commit.AST.rounding().strategy().equals(field(json, "strategy"))
            || integerField(json, "places") == null) {
            return failure(
                "ast.version", "Schema da AST desconhecido.",
                "repo run hydrate --json", "Use o schema calc.v1."
            );
        }
        Contract.Policy tracePolicy = tracePolicy(json);
        if (tracePolicy == null) {
            return failure(
                "schema.invalid", "Politica selada ausente do traco.",
                "repo run hydrate --json", "Reemita o traco com a politica selada completa."
            );
        }
        if (!policiesEqual(tracePolicy, Commit.POLICY)) return policyMismatch();
        String signature = field(json, "signature");
        if (signature == null) {
            return failure(
                "schema.invalid", "Traco sem assinatura.",
                "repo run hydrate --json", "Reemita o traco com assinatura."
            );
        }
        Contract.Ast expectedAst = new Contract.Ast(
            Commit.AST.version(), Commit.AST.expression(), tracePolicy, Commit.AST.rounding()
        );
        String expected = Commit.fnv1a(Commit.canonicalForm(expectedAst, Commit.evaluate(Commit.AST.expression())));
        if (!signature.equals(expected)) {
            return failure(
                "ast.signature", "Assinatura da AST divergente.",
                "repo run hydrate --json", "Reemita o traco com a assinatura da politica selada."
            );
        }
        if (!policiesEqual(ctx, tracePolicy)) return policyMismatch();
        Contract.Ast ast = traceAst(json, tracePolicy);
        if (ast == null) {
            return failure(
                "schema.invalid", "AST do traco invalida.",
                "repo run hydrate --json", "Reemita o traco com AST completa."
            );
        }
        Contract.Projections replay = Commit.projections(ast);
        return replay == null ? policyMismatch() : Commit.ok("hydrate", replay);
    }
}
