package calculouniversal;

public final class Composition {
    private static final Contract.Port PORTS = new Adapter();

    private Composition() {}

    public static Contract.Port usePorts() {
        return PORTS;
    }
}
