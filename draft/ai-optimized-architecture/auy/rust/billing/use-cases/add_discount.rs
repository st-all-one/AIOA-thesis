//! Discount is another row in the dispatch table, not another branch.
//! Ports stay injected; only the composition root builds concrete state.

use crate::billing::api::{AppError, DomainEvent, Invoice};
use crate::billing::use_cases::{require_i64, require_str, Ports};
use crate::json::Json;

pub(crate) fn run(ports: &mut Ports<'_>, input: &Json) -> Result<Invoice, AppError> {
    let span = "billing.add_discount";
    let id = require_str(input, "id", span)?;
    let percent = require_i64(input, "percent", span)?;
    if !(0..=100).contains(&percent) {
        return Err(AppError::invalid(
            "percent must be between 0 and 100",
            "repo run op=add_discount --input '{\"id\":\"INV-0001\",\"percent\":101}'",
            "send an integer percentage in the closed interval 0..100",
        ));
    }

    let Some(mut invoice) = ports.invoices.get(&id) else {
        return Err(AppError::not_found(
            format!("invoice '{}' does not exist", id),
            "repo run op=add_discount --input '{\"id\":\"INV-0001\",\"percent\":10}'",
            "issue the invoice first or use an existing id",
        ));
    };
    if invoice.status != "issued" {
        return Err(AppError::new(
            "E_CONFLICT",
            format!("cannot discount invoice '{}' with status '{}'", id, invoice.status),
            "repo run op=add_discount --input '{\"id\":\"INV-0001\",\"percent\":10}' after cancel",
        )
        .with_hint("discounts apply only to issued invoices"));
    }

    let at = ports.clock.now();
    ports
        .telemetry
        .span(span, &[("op", "add_discount"), ("id", id.as_str())]);

    invoice.total_minor = invoice.total_minor * (100 - percent) / 100;
    ports.invoices.save(invoice.clone())?;

    let event = DomainEvent::DiscountAdded {
        invoice_id: id.clone(),
        at: at.to_string(),
        percent,
    };
    ports.bus.publish(event);
    ports.telemetry.log_event(
        span,
        &[("event", "DiscountAdded"), ("id", id.as_str())],
    );
    Ok(invoice)
}
