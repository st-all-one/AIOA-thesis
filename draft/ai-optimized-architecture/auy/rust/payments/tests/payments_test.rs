//! Dependency direction is part of the contract: these tests use only
//! billing/api types, never billing's implementation.

use crate::billing::api::{DomainEvent, EventBus};
use crate::payments::composition::wire;
use std::cell::RefCell;

struct TestBus {
    handlers: RefCell<Vec<Box<dyn Fn(&DomainEvent)>>>,
}

impl TestBus {
    fn empty() -> Self {
        Self {
            handlers: RefCell::new(Vec::new()),
        }
    }
}

impl EventBus for TestBus {
    fn publish(&self, event: DomainEvent) {
        for handler in self.handlers.borrow().iter() {
            handler(&event);
        }
    }

    fn subscribe(&self, handler: Box<dyn Fn(&DomainEvent) + 'static>) {
        self.handlers.borrow_mut().push(handler);
    }
}

fn issued() -> DomainEvent {
    DomainEvent::InvoiceIssued {
        invoice_id: "INV-0001".to_string(),
        at: "2026-01-02T03:04:05Z".to_string(),
        number: "0001".to_string(),
    }
}

#[test]
fn payments_receives_only_invoice_issued() {
    let bus = TestBus::empty();
    let payments = wire(&bus);
    bus.publish(issued());
    bus.publish(DomainEvent::DiscountAdded {
        invoice_id: "INV-0001".to_string(),
        at: "2026-01-02T03:04:05Z".to_string(),
        percent: 10,
    });

    let receipts = payments.received();
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].invoice_id, "INV-0001");
    assert_eq!(receipts[0].at, "2026-01-02T03:04:05Z");
}

#[test]
fn payments_never_sees_events_published_before_subscription() {
    let bus = TestBus::empty();
    bus.publish(issued());
    let payments = wire(&bus);
    assert!(payments.received().is_empty());
}
