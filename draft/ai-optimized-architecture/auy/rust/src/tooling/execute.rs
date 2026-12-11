//! One execution path for the CLI `run` verb and the generated golden fixture.
//! Both therefore observe the same events, projections and receipts.

use crate::billing::api::AppError;
use crate::billing::composition::BillingRuntime;
use crate::billing::use_cases::dispatch;
use crate::json::Json;
use crate::payments::composition::wire;
use crate::tooling::projections::{project, ProjectionContext, PROJECTIONS};

const ACTOR: &str = "owner@example.invalid";

pub(crate) fn execute(
    op: &str,
    input: &Json,
    selected: &[String],
) -> Result<Json, AppError> {
    let mut runtime = BillingRuntime::empty();
    let payments = wire(&runtime.bus);
    if op != "issue_invoice" {
        runtime.seed_invoice("INV-0001", "A", 1000);
    }

    let mut ports = runtime.ports();
    let result = dispatch(op, &mut ports, input)?;
    drop(ports);

    let events = runtime.bus.events();
    let Some(event) = events.last() else {
        return Err(AppError::new(
            "E_INTERNAL",
            "operation completed without publishing an event",
            "cargo run --bin repo -- --json run op=issue_invoice --input '{\"sku\":\"A\",\"amountMinor\":1000}'",
        ));
    };
    let context = ProjectionContext {
        doc: &result.doc,
        event,
        at: event.at(),
        actor: ACTOR,
    };

    let mut projections = Json::obj();
    for projection in PROJECTIONS {
        if selected.is_empty() || selected.iter().any(|id| id == projection.id) {
            projections.push(projection.id, project(projection.id, &context)?);
        }
    }

    let mut value = Json::obj();
    value.push("op", Json::str(result.op));
    value.push("terminal", Json::boolean(result.terminal));
    value.push("error", Json::str(result.error));
    value.push("invoice", result.invoice.to_json());
    value.push("table", Json::str(runtime.invoices.table()));
    value.push(
        "events",
        Json::arr(events.iter().map(|event| event.to_json()).collect()),
    );
    value.push("projections", projections);
    let mut payments_value = Json::obj();
    payments_value.push(
        "received",
        Json::arr(
            payments
                .received()
                .iter()
                .map(|receipt| receipt.to_json())
                .collect(),
        ),
    );
    value.push("payments", payments_value);
    value.push(
        "telemetry",
        Json::arr(
            runtime
                .telemetry
                .records()
                .iter()
                .map(|record| Json::str(record))
                .collect(),
        ),
    );
    Ok(value)
}
