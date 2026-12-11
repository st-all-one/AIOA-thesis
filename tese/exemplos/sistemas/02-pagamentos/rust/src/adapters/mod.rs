use crate::api::{Clock, Event, IdGen, Listener, Receipt, Receipts};
use std::cell::RefCell;

pub struct MemoryReceipts {
    rows: RefCell<Vec<Receipt>>,
}

impl Default for MemoryReceipts {
    fn default() -> Self {
        Self {
            rows: RefCell::new(Vec::new()),
        }
    }
}

impl Receipts for MemoryReceipts {
    fn save(&self, receipt: &Receipt) -> bool {
        let mut rows = self.rows.borrow_mut();
        if rows.iter().any(|row| row.event_id == receipt.event_id) {
            return false;
        }
        rows.push(receipt.clone());
        true
    }

    fn count(&self) -> usize {
        self.rows.borrow().len()
    }

    fn first(&self) -> Option<Receipt> {
        self.rows.borrow().first().cloned()
    }
}

pub struct DeclaredListener;

impl Listener for DeclaredListener {
    fn accept(&self, schema: &str, event: &str, operation: &str) -> bool {
        schema == "event/1" && event == "InvoiceIssued" && operation == "record_received"
    }

    fn on_event(&self, _event: &Event) {}
}

pub struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> &'static str {
        "2026-01-02T03:04:05Z"
    }
}

pub struct FixedIds;

impl IdGen for FixedIds {
    fn next(&self) -> &'static str {
        "REC-0001"
    }
}

pub struct EventBus {
    listeners: Vec<Box<dyn Fn(&Event)>>,
}

impl Default for EventBus {
    fn default() -> Self {
        Self {
            listeners: Vec::new(),
        }
    }
}

impl EventBus {
    pub fn subscribe(&mut self, listener: Box<dyn Fn(&Event)>) {
        self.listeners.push(listener);
    }

    pub fn publish(&self, event: &Event) {
        for listener in &self.listeners {
            listener(event);
        }
    }
}
