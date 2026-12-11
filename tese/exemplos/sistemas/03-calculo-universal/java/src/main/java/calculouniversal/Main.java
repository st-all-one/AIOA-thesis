package calculouniversal;

import java.nio.charset.StandardCharsets;

public final class Main {
    private Main() {}

    public static Contract.Envelope dispatch(String verb, String input) {
        if ("commit".equals(verb)) {
            Contract.Projections data = Commit.projections(Commit.AST);
            return data == null ? Commit.unmatched() : Commit.ok("commit", data);
        }
        if ("hydrate".equals(verb)) {
            return Hydrate.hydrate(input, Commit.POLICY);
        }
        return Commit.unmatched();
    }

    public static void main(String[] args) throws Exception {
        String verb = args.length > 0 ? args[0] : "";
        String input = "hydrate".equals(verb)
            ? new String(System.in.readAllBytes(), StandardCharsets.UTF_8)
            : "{}";
        Contract.Envelope envelope = dispatch(verb, input);
        System.out.println(Json.envelope(envelope));
        if (!envelope.success()) System.exit(2);
    }
}
