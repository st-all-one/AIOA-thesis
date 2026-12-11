//! Dispatch is data, not an if-chain: adding an operation adds one row.
//! Unknown input fails loud and lists the closed set — no silent fallthrough.

pub(crate) mod add_discount;
pub(crate) mod cancel_invoice;
pub(crate) mod issue_invoice;

use crate::billing::api::{AppError, Clock, EventBus, IdGen, Invoice, Invoices, Telemetry};
use crate::json::Json;

pub(crate) struct Ports<'a> {
    pub(crate) invoices: &'a mut dyn Invoices,
    pub(crate) clock: &'a dyn Clock,
    pub(crate) ids: &'a mut dyn IdGen,
    pub(crate) bus: &'a dyn EventBus,
    pub(crate) telemetry: &'a mut dyn Telemetry,
}

pub(crate) struct Operation {
    pub(crate) id: &'static str,
    pub(crate) terminal: bool,
    pub(crate) error: &'static str,
    pub(crate) run: fn(&mut Ports<'_>, &Json) -> Result<Invoice, AppError>,
}

#[derive(Debug)]
pub(crate) struct DispatchResult {
    pub(crate) op: &'static str,
    pub(crate) terminal: bool,
    pub(crate) error: &'static str,
    pub(crate) invoice: Invoice,
    pub(crate) doc: crate::billing::api::InvoiceDoc,
}

pub(crate) const OPERATIONS: &[Operation] = &[
    Operation {
        id: "issue_invoice",
        terminal: true,
        error: "E_INVALID",
        run: issue_invoice::run,
    },
    Operation {
        id: "cancel_invoice",
        terminal: true,
        error: "E_NOT_FOUND",
        run: cancel_invoice::run,
    },
    Operation {
        id: "add_discount",
        terminal: true,
        error: "E_INVALID",
        run: add_discount::run,
    },
];

pub(crate) fn op_options() -> Vec<String> {
    OPERATIONS.iter().map(|operation| operation.id.to_string()).collect()
}

pub(crate) fn dispatch(
    op: &str,
    ports: &mut Ports<'_>,
    input: &Json,
) -> Result<DispatchResult, AppError> {
    let Some(operation) = OPERATIONS.iter().find(|operation| operation.id == op) else {
        return Err(AppError::unmatched("op", op, &op_options()));
    };
    let invoice = (operation.run)(ports, input)?;
    let policy = crate::billing::api::Policy::trace_v1();
    let doc = crate::billing::api::InvoiceDoc::new(&invoice.number, &invoice.lines, policy).seal();
    Ok(DispatchResult {
        op: operation.id,
        terminal: operation.terminal,
        error: operation.error,
        invoice,
        doc,
    })
}

pub(crate) fn require_str(input: &Json, key: &str, span: &str) -> Result<String, AppError> {
    let value = input.get(key).ok_or_else(|| {
        AppError::schema(
            format!("missing field '{}'", key),
            format!("{} --input '{{\"{}\":\"...\"}}'", span, key),
            "send a JSON object with the required field",
        )
    })?;
    value.as_str().map(str::to_string).ok_or_else(|| {
        AppError::schema(
            format!("field '{}' must be a string", key),
            format!("{} --input '{{\"{}\":\"...\"}}'", span, key),
            "use a quoted string value",
        )
    })
}

pub(crate) fn require_i64(input: &Json, key: &str, span: &str) -> Result<i64, AppError> {
    let value = input.get(key).ok_or_else(|| {
        AppError::schema(
            format!("missing field '{}'", key),
            format!("{} --input '{{\"{}\":0}}'", span, key),
            "send an integer amount in minor units",
        )
    })?;
    value.as_i64().ok_or_else(|| {
        AppError::schema(
            format!("field '{}' must be an integer", key),
            format!("{} --input '{{\"{}\":0}}'", span, key),
            "use a 64-bit integer without decimals",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_has_three_terminal_operations() {
        assert_eq!(op_options(), vec![
            "issue_invoice".to_string(),
            "cancel_invoice".to_string(),
            "add_discount".to_string()
        ]);
        assert!(OPERATIONS.iter().all(|operation| operation.terminal));
    }
}
