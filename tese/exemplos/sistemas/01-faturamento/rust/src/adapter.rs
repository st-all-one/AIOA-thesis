
use std::cell::RefCell;
use crate::contract::{Event, FIXED_CLOCK, FIXED_ID};

pub struct Adapter {
    pub clock: &'static str,
    events: RefCell<Vec<Event>>,
}

impl Adapter {
    pub fn fixed() -> Self {
        Self { clock: FIXED_CLOCK, events: RefCell::new(Vec::new()) }
    }

    pub fn new_id(&self) -> String { FIXED_ID.to_string() }

    pub fn publish(&self, event: Event) {
        self.events.borrow_mut().push(event);
    }

    pub fn events(&self) -> Vec<Event> { self.events.borrow().clone() }
}
