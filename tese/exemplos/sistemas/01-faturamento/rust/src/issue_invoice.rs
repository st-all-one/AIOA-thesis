
use crate::adapter::Adapter;
use crate::contract::{Event, Invoice, Line};

pub fn issue_invoice(adapter: &Adapter) -> Result<(Invoice, Event), crate::contract::Error> {
    let lines = vec![
        Line { sku: "A".to_string(), qty: 2, unit_minor: 10000 },
        Line { sku: "B".to_string(), qty: 1, unit_minor: 5000 },
    ];
    let subtotal = lines.iter().map(|l| l.qty * l.unit_minor).sum();
    let invoice = Invoice {
        id: adapter.new_id(),
        lines,
        subtotal_minor: subtotal,
        discount_percent: 0,
        total_minor: subtotal,
        status: "issued",
    };
    let event = Event {
        name: "InvoiceIssued",
        schema: "event/1",
        listeners: vec!["payments.record_received"],
        order: 1,
    };
    adapter.publish(event.clone());
    Ok((invoice, event))
}
