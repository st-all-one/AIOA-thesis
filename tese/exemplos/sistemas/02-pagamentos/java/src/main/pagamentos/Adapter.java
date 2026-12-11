package pagamentos;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.ArrayList;
import java.util.List;

public final class Adapter {
    private Adapter() {}

    public static final class MemoryReceipts implements Contract.Receipts {
        private final List<Contract.Receipt> rows = new ArrayList<>();

        @Override
        public synchronized boolean save(Contract.Receipt receipt) {
            for (Contract.Receipt row : rows) {
                if (row.eventId().equals(receipt.eventId())) return false;
            }
            rows.add(receipt);
            return true;
        }

        @Override
        public synchronized int count() {
            return rows.size();
        }

        @Override
        public synchronized Contract.Receipt first() {
            return rows.isEmpty() ? null : rows.get(0);
        }
    }

    public static final class DeclaredListener implements Contract.Listener {
        @Override
        public boolean accept(String schema, String event, String operation) {
            return schema.equals(Contract.SCHEMA)
                && event.equals(Contract.EVENT_NAME)
                && operation.equals(Contract.OPERATION);
        }
    }

    public static final class FixedClock implements Contract.Clock {
        @Override
        public String now() {
            return "2026-01-02T03:04:05Z";
        }
    }

    public static final class FixedIds implements Contract.IdGen {
        @Override
        public String next() {
            return "REC-0001";
        }
    }

    public static final class Sha256 implements Contract.Hasher {
        @Override
        public String digest(String canonical) {
            try {
                byte[] sum = MessageDigest.getInstance("SHA-256")
                    .digest(canonical.getBytes(StandardCharsets.UTF_8));
                StringBuilder out = new StringBuilder(sum.length * 2);
                for (byte value : sum) {
                    out.append(String.format("%02x", value & 0xff));
                }
                return out.toString();
            } catch (NoSuchAlgorithmException error) {
                throw new IllegalStateException("SHA-256 indisponível", error);
            }
        }
    }

    @FunctionalInterface
    public interface Handler {
        void accept(Contract.InvoiceIssued invoice);
    }

    public static final class EventBus {
        private final List<Handler> handlers = new ArrayList<>();

        public void subscribe(Handler handler) {
            handlers.add(handler);
        }

        public void publish(Contract.InvoiceIssued invoice) {
            for (Handler handler : handlers) handler.accept(invoice);
        }
    }
}
