
use crate::adapter::Adapter;
use crate::contract::{Error, Event, Invoice};

pub fn cancel_invoice(adapter: &Adapter, invoice: Invoice) -> Result<(Invoice, Event), Error> {
    if invoice.status == "cancelled" {
        return Err(Error {
            code: "invoice.conflict",
            message: "Nota já cancelada.",
            reproduce: "repo run cancel_invoice --json",
            hint: "Cancele uma nota emitida ou com desconto",
            retryable: false,
        });
    }
    let mut next = invoice;
    next.status = "cancelled";
    let event = Event {
        name: "InvoiceCancelled",
        schema: "event/1",
        listeners: vec![],
        order: 2,
    };
    adapter.publish(event.clone());
    Ok((next, event))
}
