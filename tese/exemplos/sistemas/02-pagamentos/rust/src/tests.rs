use crate::api::{Event, InvoiceIssued, Listener, Receipts, record_received};
use crate::composition::Runtime;

struct Ports {
    receipts: crate::adapters::MemoryReceipts,
    listener: crate::adapters::DeclaredListener,
    clock: crate::adapters::FixedClock,
    ids: crate::adapters::FixedIds,
}

impl Ports {
    fn new() -> Self {
        Self {
            receipts: crate::adapters::MemoryReceipts::default(),
            listener: crate::adapters::DeclaredListener,
            clock: crate::adapters::FixedClock,
            ids: crate::adapters::FixedIds,
        }
    }
}

fn invoice() -> InvoiceIssued {
    InvoiceIssued {
        invoice_id: "INV-0001".to_string(),
        amount_minor: 22500,
    }
}

#[test]
fn one_receipt_from_matching_event() {
    let ports = Ports::new();
    let value = record_received(
        "event/1",
        "InvoiceIssued",
        "record_received",
        &Event::InvoiceIssued(invoice()),
        &ports.listener,
        &ports.receipts,
        &ports.clock,
        &ports.ids,
    )
    .expect("matching event");
    assert_eq!(value.name, "Recebimento REC-0001");
    assert_eq!(value.value, "R$ 225,00");
    assert_eq!(ports.receipts.count(), 1);
}

#[test]
fn replay_does_not_create_second_receipt() {
    let ports = Ports::new();
    for _ in 0..2 {
        record_received(
            "event/1",
            "InvoiceIssued",
            "record_received",
            &Event::InvoiceIssued(invoice()),
            &ports.listener,
            &ports.receipts,
            &ports.clock,
            &ports.ids,
        )
        .expect("matching event");
    }
    assert_eq!(ports.receipts.count(), 1);
}

#[test]
fn unknown_schema_fails_loud() {
    let ports = Ports::new();
    let error = record_received(
        "event/unknown",
        "InvoiceIssued",
        "record_received",
        &Event::InvoiceIssued(invoice()),
        &ports.listener,
        &ports.receipts,
        &ports.clock,
        &ports.ids,
    )
    .expect_err("unknown schema");
    assert_eq!(error.code, "unmatched.error");
    assert_eq!(ports.receipts.count(), 0);
}

#[test]
fn undeclared_listener_fails_loud() {
    struct Closed;
    impl Listener for Closed {
        fn accept(&self, _: &str, _: &str, _: &str) -> bool { false }
        fn on_event(&self, _: &Event) {}
    }
    let ports = Ports::new();
    let error = record_received(
        "event/1",
        "InvoiceIssued",
        "record_received",
        &Event::InvoiceIssued(invoice()),
        &Closed,
        &ports.receipts,
        &ports.clock,
        &ports.ids,
    )
    .expect_err("closed listener");
    assert_eq!(error.code, "unmatched.error");
}

#[test]
fn bus_subscription_delivers_matching_event() {
    let runtime = Runtime::wired();
    runtime.bus.publish(&Event::InvoiceIssued(invoice()));
    assert_eq!(runtime.receipts.count(), 1);
}
