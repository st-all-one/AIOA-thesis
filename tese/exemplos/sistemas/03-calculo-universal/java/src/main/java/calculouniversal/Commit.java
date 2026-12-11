package calculouniversal;

import java.math.BigInteger;

public final class Commit {
    public static final Contract.Policy POLICY = new Contract.Policy(
        Contract.SEAL_POLICY_ID, Contract.ENCODER, Contract.ROUND_STRATEGY,
        Contract.CONTEXT_LABEL, Contract.ACTOR_HASH
    );

    public static final Contract.Ast AST = new Contract.Ast(
        "calc.v1",
        new Contract.Expression(10000, new Contract.Rational(1475, 10000), 3),
        POLICY,
        new Contract.Rounding(Contract.ROUND_STRATEGY, 2)
    );

    private Commit() {}

    public static Contract.Rational evaluate(Contract.Expression expression) {
        Contract.Rational base = new Contract.Rational(
            expression.rate().n() + expression.rate().d(), expression.rate().d()
        );
        Contract.Rational result = new Contract.Rational(1, 1);
        for (int i = 0; i < expression.time(); i++) {
            result = multiply(result, base);
        }
        return multiply(new Contract.Rational(expression.principal(), 1), result);
    }

    public static Contract.Rational multiply(Contract.Rational a, Contract.Rational b) {
        BigInteger n = BigInteger.valueOf(a.n()).multiply(BigInteger.valueOf(b.n()));
        BigInteger d = BigInteger.valueOf(a.d()).multiply(BigInteger.valueOf(b.d()));
        BigInteger g = n.gcd(d);
        return new Contract.Rational(n.divide(g).longValueExact(), d.divide(g).longValueExact());
    }

    public static String roundNbr5891(Contract.Rational value, int places) {
        BigInteger scale = BigInteger.TEN.pow(places);
        BigInteger scaled = BigInteger.valueOf(value.n()).multiply(scale);
        BigInteger[] division = scaled.divideAndRemainder(BigInteger.valueOf(value.d()));
        BigInteger cents = division[0];
        if (division[1].multiply(BigInteger.TWO).compareTo(BigInteger.valueOf(value.d())) >= 0) {
            cents = cents.add(BigInteger.ONE);
        }
        BigInteger[] parts = cents.divideAndRemainder(scale);
        String whole = parts[0].toString().replaceAll("\\B(?=(\\d{3})+(?!\\d))", ".");
        return whole + "," + String.format("%" + places + "s", parts[1].toString()).replace(' ', '0');
    }

    public static String fnv1a(String input) {
        long hash = 0x811c9dc5L;
        for (byte b : input.getBytes(java.nio.charset.StandardCharsets.UTF_8)) {
            hash ^= b & 0xff;
            hash *= 0x01000193L;
        }
        return String.format("%08x", hash & 0xffffffffL);
    }

    public static String canonicalForm(Contract.Ast ast, Contract.Rational result) {
        return String.join("|",
            "calc.v1",
            "C=" + ast.expression().principal(),
            "J=" + ast.expression().rate().n() + "/" + ast.expression().rate().d(),
            "T=" + ast.expression().time(),
            "N=" + result.n(),
            "D=" + result.d(),
            "R=" + ast.rounding().strategy(),
            "P=" + ast.rounding().places(),
            "E=" + ast.policy().encoder(),
            "X=" + ast.policy().contextLabel(),
            "S=" + ast.policy().sealPolicyId(),
            "A=" + ast.policy().actorHash()
        );
    }

    public static boolean policyValid(Contract.Policy policy) {
        return policy.sealPolicyId().equals(POLICY.sealPolicyId())
            && policy.encoder().equals(POLICY.encoder())
            && policy.roundStrategy().equals(POLICY.roundStrategy())
            && policy.contextLabel().equals(POLICY.contextLabel())
            && policy.actorHash().equals(POLICY.actorHash());
    }

    public static boolean strategyAllowed(String strategy) {
        return Contract.ROUND_STRATEGIES.contains(strategy);
    }

    public static Contract.Semantic semantic() {
        return new Contract.Semantic(
            "calc.amount", "Montante", "money", "R$ 15.109,78", "pt-BR", "saved",
            "10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891 para 2 casas"
        );
    }

    public static Contract.Projections projections(Contract.Ast ast) {
        Composition.usePorts();
        if (!policyValid(ast.policy()) || !strategyAllowed(ast.rounding().strategy())) {
            return null;
        }
        Contract.Rational finalResult = evaluate(ast.expression());
        String signature = fnv1a(canonicalForm(ast, finalResult));
        Contract.Semantic sem = semantic();
        String sortedJson = "{\"alternative\":" + Json.quote(sem.alternative())
            + ",\"id\":" + Json.quote(sem.id())
            + ",\"lang\":" + Json.quote(sem.lang())
            + ",\"name\":" + Json.quote(sem.name())
            + ",\"nature\":" + Json.quote(sem.nature())
            + ",\"status\":" + Json.quote(sem.status())
            + ",\"value\":" + Json.quote(sem.value()) + "}";
        return new Contract.Projections(
            sem,
            sortedJson,
            "Montante: " + sem.value() + " (pt-BR, BRL); NBR 5891, 2 casas; assinatura " + signature + ".",
            new Contract.Trace(ast, finalResult, ast.rounding().strategy(), signature)
        );
    }

    public static Contract.Envelope ok(String command, Contract.Projections data) {
        return new Contract.Envelope(true, command, new Contract.ProjectionData(data), null, java.util.List.of());
    }

    public static Contract.Envelope unmatched() {
        return new Contract.Envelope(
            false, "commit", null,
            new Contract.StructuredError(
                "unmatched.operation", "Operacao desconhecida.",
                "repo run <verb> --json", "Operacoes validas: commit, hydrate", false
            ),
            java.util.List.of()
        );
    }
}
