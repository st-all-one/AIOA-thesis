//! Synchronous bus: handlers run in subscription order and events keep order.

use crate::billing::api::{DomainEvent, EventBus};
use std::cell::RefCell;

pub(crate) struct InMemoryEventBus {
    handlers: RefCell<Vec<Box<dyn Fn(&DomainEvent)>>>,
    events: RefCell<Vec<DomainEvent>>,
}

impl InMemoryEventBus {
    pub(crate) fn empty() -> Self {
        Self {
            handlers: RefCell::new(Vec::new()),
            events: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn events(&self) -> Vec<DomainEvent> {
        self.events.borrow().clone()
    }
}

impl EventBus for InMemoryEventBus {
    fn publish(&self, event: DomainEvent) {
        for handler in self.handlers.borrow().iter() {
            handler(&event);
        }
        self.events.borrow_mut().push(event);
    }

    fn subscribe(&self, handler: Box<dyn Fn(&DomainEvent) + 'static>) {
        self.handlers.borrow_mut().push(handler);
    }
}
