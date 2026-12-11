//! Cancellation is a state transition with an explicit event and one span name.
//! No clock, id generator or store is created here — all arrive as ports.

use crate::billing::api::{AppError, DomainEvent, Invoice};
use crate::billing::use_cases::{require_str, Ports};
use crate::json::Json;

pub(crate) fn run(ports: &mut Ports<'_>, input: &Json) -> Result<Invoice, AppError> {
    let span = "billing.cancel_invoice";
    let id = require_str(input, "id", span)?;

    let Some(mut invoice) = ports.invoices.get(&id) else {
        return Err(AppError::not_found(
            format!("invoice '{}' does not exist", id),
            "repo run op=cancel_invoice --input '{\"id\":\"INV-0001\"}'",
            "issue the invoice first or use an existing id",
        ));
    };
    if invoice.status == "cancelled" {
        return Err(AppError::new(
            "E_CONFLICT",
            format!("invoice '{}' is already cancelled", id),
            "repo run op=cancel_invoice --input '{\"id\":\"INV-0001\"}' twice",
        )
        .with_hint("cancellation is idempotent only at the event level; repeat is a conflict"));
    }

    let at = ports.clock.now();
    ports
        .telemetry
        .span(span, &[("op", "cancel_invoice"), ("id", id.as_str())]);

    invoice.status = "cancelled";
    ports.invoices.save(invoice.clone())?;

    let event = DomainEvent::InvoiceCancelled {
        invoice_id: id.clone(),
        at: at.to_string(),
    };
    ports.bus.publish(event);
    ports.telemetry.log_event(
        span,
        &[("event", "InvoiceCancelled"), ("id", id.as_str())],
    );
    Ok(invoice)
}
