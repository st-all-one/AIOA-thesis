package calculouniversal;

import java.nio.file.Files;
import java.nio.file.Path;

public final class CommitTest {
    private static int assertions;

    private CommitTest() {}

    private static void check(boolean condition, String message) {
        assertions++;
        if (!condition) throw new AssertionError(message);
    }

    private static String golden(String name) throws Exception {
        return Files.readString(Path.of("golden", name));
    }

    public static void main(String[] args) throws Exception {
        Contract.Rational result = Commit.evaluate(Commit.AST.expression());
        check(result.equals(new Contract.Rational(96702579, 6400)), "racional exato");
        check("15.109,78".equals(Commit.roundNbr5891(result, 2)), "arredondamento NBR5891");

        Contract.Projections data = Commit.projections(Commit.AST);
        check(data != null, "projecoes");
        String commitJson = Json.envelope(Commit.ok("commit", data));
        check(Json.canonical(commitJson).equals(Json.canonical(golden("commit.json"))), "golden commit");

        String trace = Json.envelope(Commit.ok("commit", data));
        Contract.Envelope replay = Hydrate.hydrate(trace, Commit.POLICY);
        Contract.Envelope replayAgain = Hydrate.hydrate(trace, Commit.POLICY);
        check(replay.success() && replayAgain.success(), "replay");
        check(Json.canonical(Json.envelope(replay)).equals(Json.canonical(Json.envelope(replayAgain))), "dupla hidratacao");
        check(replay.data().projections().trace().signature().equals(data.trace().signature()), "assinatura preservada");
        check(Json.canonical(Json.envelope(replay)).equals(Json.canonical(golden("replay.json"))), "golden replay");

        Contract.Policy foreignCtx = new Contract.Policy(
            "policy.outra.v1", Contract.ENCODER, Contract.ROUND_STRATEGY,
            Contract.CONTEXT_LABEL, Contract.ACTOR_HASH
        );
        Contract.Envelope mismatch = Hydrate.hydrate(trace, foreignCtx);
        check(mismatch.error() != null && "policy.mismatch".equals(mismatch.error().code()), "policy mismatch");
        check(Json.canonical(Json.envelope(mismatch)).equals(Json.canonical(golden("policy_mismatch.json"))), "golden mismatch");

        String rendered = Json.envelope(Commit.ok("commit", data)).toLowerCase();
        for (String needle : new String[] {"@", "uuid", "token", "username", "/home/", "2026-"}) {
            check(!rendered.contains(needle), "PII: " + needle);
        }
        check(Contract.ACTOR_HASH.equals("a7f3c9"), "ator curto");
        check(Commit.strategyAllowed("NBR5891") && !Commit.strategyAllowed("HALF_UP"), "conjunto fechado");
        check(Commit.fnv1a("calc.v1|A=a7f3c9").equals(Commit.fnv1a("calc.v1|A=a7f3c9")), "determinismo");
        check(!Commit.fnv1a("calc.v1|A=a7f3c9").equals(Commit.fnv1a("calc.v1|A=a7f3ca")), "assinatura distinta");
        check("unmatched.operation".equals(Commit.unmatched().error().code()), "erro nao casado");
        check("policy.mismatch".equals(Hydrate.policyMismatch().error().code()), "erro de politica");
        check(Contract.SYSTEM.equals("calculo-universal") && Contract.OPERATIONS.equals(java.util.List.of("commit", "hydrate")), "metadados");
        check("schema.invalid".equals(Hydrate.hydrate("{\"roundStrategy\":\"HALF_UP\"}", Commit.POLICY).error().code()), "estrategia antes de recomputar");
        check("ast.version".equals(Hydrate.hydrate(trace.replace("calc.v1", "calc.v2"), Commit.POLICY).error().code()), "schema desconhecido");
        check("ast.signature".equals(Hydrate.hydrate(trace.replace(data.trace().signature(), "deadbeef"), Commit.POLICY).error().code()), "assinatura invalida");
        check(Json.canonical(golden("unmatched.json")).contains("unmatched.operation"), "golden unmatched");
        check(!Files.readString(Path.of("MODULE.md")).isBlank(), "modulo");

        System.out.println("8 tests passed, " + assertions + " assertions");
    }
}
