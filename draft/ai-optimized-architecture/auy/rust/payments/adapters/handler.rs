//! The only crossing between modules is the published fact, not a type from
//! billing's implementation. Irrelevant events are ignored, not guessed at.

use crate::billing::api::DomainEvent;
use crate::payments::api::{Payments, Receipt};
use std::cell::RefCell;

pub(crate) struct InvoiceIssuedHandler {
    receipts: RefCell<Vec<Receipt>>,
}

impl InvoiceIssuedHandler {
    pub(crate) fn empty() -> Self {
        Self {
            receipts: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn handle(&self, event: &DomainEvent) {
        if let DomainEvent::InvoiceIssued { invoice_id, at, .. } = event {
            self.receipts.borrow_mut().push(Receipt {
                invoice_id: invoice_id.clone(),
                at: at.clone(),
            });
        }
    }
}

impl Payments for InvoiceIssuedHandler {
    fn received(&self) -> Vec<Receipt> {
        self.receipts.borrow().clone()
    }
}
