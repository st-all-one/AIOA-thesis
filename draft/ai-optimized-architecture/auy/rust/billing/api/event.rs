//! Domain events are immutable facts; payloads contain no personal data.

use crate::json::Json;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DomainEvent {
    InvoiceIssued {
        invoice_id: String,
        at: String,
        number: String,
    },
    DiscountAdded {
        invoice_id: String,
        at: String,
        percent: i64,
    },
    InvoiceCancelled {
        invoice_id: String,
        at: String,
    },
}

impl DomainEvent {
    pub fn kind(&self) -> &'static str {
        match self {
            DomainEvent::InvoiceIssued { .. } => "InvoiceIssued",
            DomainEvent::DiscountAdded { .. } => "DiscountAdded",
            DomainEvent::InvoiceCancelled { .. } => "InvoiceCancelled",
        }
    }

    pub fn invoice_id(&self) -> &str {
        match self {
            DomainEvent::InvoiceIssued { invoice_id, .. }
            | DomainEvent::DiscountAdded { invoice_id, .. }
            | DomainEvent::InvoiceCancelled { invoice_id, .. } => invoice_id,
        }
    }

    pub fn at(&self) -> &str {
        match self {
            DomainEvent::InvoiceIssued { at, .. }
            | DomainEvent::DiscountAdded { at, .. }
            | DomainEvent::InvoiceCancelled { at, .. } => at,
        }
    }

    pub(crate) fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("kind", Json::str(self.kind()));
        value.push("invoiceId", Json::str(self.invoice_id()));
        value.push("at", Json::str(self.at()));
        match self {
            DomainEvent::InvoiceIssued { number, .. } => {
                value.push("number", Json::str(number));
            }
            DomainEvent::DiscountAdded { percent, .. } => {
                value.push("percent", Json::num(*percent));
            }
            DomainEvent::InvoiceCancelled { .. } => {}
        }
        value
    }
}
