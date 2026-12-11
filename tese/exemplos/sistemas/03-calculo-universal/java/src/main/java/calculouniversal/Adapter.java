package calculouniversal;

public final class Adapter implements Contract.Port {
    @Override public String now() { return "fixed"; }
    @Override public String newId() { return "fixed"; }
    @Override public void emit(String event) {}
}
