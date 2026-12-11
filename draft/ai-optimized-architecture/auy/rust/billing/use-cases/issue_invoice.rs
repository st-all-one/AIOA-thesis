//! One operation, injected ports, no construction of adapters here.
//! The span name is also the log-event name: one searchable unit of work.

use crate::billing::api::{AppError, DomainEvent, Invoice, Line};
use crate::billing::use_cases::{require_i64, require_str, Ports};
use crate::json::Json;

pub(crate) fn run(ports: &mut Ports<'_>, input: &Json) -> Result<Invoice, AppError> {
    let span = "billing.issue_invoice";
    let sku = require_str(input, "sku", span)?;
    let amount_minor = require_i64(input, "amountMinor", span)?;
    if amount_minor < 0 {
        return Err(AppError::invalid(
            "amountMinor must be non-negative",
            "repo run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":-1}'",
            "use a non-negative integer in minor units",
        ));
    }
    if sku.is_empty() {
        return Err(AppError::invalid(
            "sku must not be empty",
            "repo run op=issue_invoice --input '{\"sku\":\"\",\"amountMinor\":1000}'",
            "send a non-empty sku",
        ));
    }

    let at = ports.clock.now();
    let id = ports.ids.next();
    let number = match id.strip_prefix("INV-") {
        Some(value) => value.to_string(),
        None => id.clone(),
    };
    ports
        .telemetry
        .span(span, &[("op", "issue_invoice"), ("id", id.as_str())]);

    let line = Line {
        sku: sku.clone(),
        description: sku,
        amount_minor,
    };
    let invoice = Invoice {
        id: id.clone(),
        number: number.clone(),
        lines: vec![line],
        total_minor: amount_minor,
        status: "issued",
    };
    ports.invoices.save(invoice.clone())?;

    let event = DomainEvent::InvoiceIssued {
        invoice_id: id.clone(),
        at: at.to_string(),
        number,
    };
    ports.bus.publish(event);
    ports
        .telemetry
        .log_event(span, &[("event", "InvoiceIssued"), ("id", id.as_str())]);
    Ok(invoice)
}
