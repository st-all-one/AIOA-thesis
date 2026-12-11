//! Wires the listener to the shared bus; no billing implementation is imported.

use crate::billing::api::EventBus;
use crate::payments::adapters::handler::InvoiceIssuedHandler;
use crate::payments::api::Payments;
use std::rc::Rc;

pub(crate) fn wire(bus: &dyn EventBus) -> Rc<dyn Payments> {
    let handler = Rc::new(InvoiceIssuedHandler::empty());
    let listener = handler.clone();
    bus.subscribe(Box::new(move |event| listener.handle(event)));
    handler
}
