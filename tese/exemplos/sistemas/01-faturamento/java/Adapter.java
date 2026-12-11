import java.util.ArrayList;
import java.util.List;

final class Adapter {
    final String clock = Contract.FIXED_CLOCK;
    private final List<Event> events = new ArrayList<>();

    String newId() { return Contract.FIXED_ID; }
    void publish(Event event) { events.add(event); }
    List<Event> recorded() { return List.copyOf(events); }
}
