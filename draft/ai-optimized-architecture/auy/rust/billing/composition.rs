//! The only place that constructs concrete adapters and binds the graph.

use crate::billing::adapters::clock::FixedClock;
use crate::billing::adapters::event_bus::InMemoryEventBus;
use crate::billing::adapters::idgen::SequenceIdGen;
use crate::billing::adapters::memory::InMemoryInvoices;
use crate::billing::adapters::telemetry::RecordingTelemetry;
use crate::billing::api::{AddDiscount, AppError, CancelInvoice, Invoice, Invoicing, IssueInvoice, Line};
use crate::billing::use_cases::{dispatch, Ports};
use crate::json::Json;

pub(crate) struct BillingRuntime {
    pub(crate) invoices: InMemoryInvoices,
    pub(crate) clock: FixedClock,
    pub(crate) ids: SequenceIdGen,
    pub(crate) bus: InMemoryEventBus,
    pub(crate) telemetry: RecordingTelemetry,
}

impl BillingRuntime {
    pub(crate) fn empty() -> Self {
        Self {
            invoices: InMemoryInvoices::empty(),
            clock: FixedClock,
            ids: SequenceIdGen::starting_at(1),
            bus: InMemoryEventBus::empty(),
            telemetry: RecordingTelemetry::empty(),
        }
    }

    /// Fixture seed for standalone CLI operations; writes directly to the
    /// adapter so no `InvoiceIssued` event is fabricated.
    pub(crate) fn seed_invoice(&mut self, id: &str, sku: &str, amount_minor: i64) {
        let number = match id.strip_prefix("INV-") {
            Some(value) => value.to_string(),
            None => id.to_string(),
        };
        self.invoices.seed(Invoice {
            id: id.to_string(),
            number,
            lines: vec![Line {
                sku: sku.to_string(),
                description: sku.to_string(),
                amount_minor,
            }],
            total_minor: amount_minor,
            status: "issued",
        });
    }

    pub(crate) fn ports(&mut self) -> Ports<'_> {
        Ports {
            invoices: &mut self.invoices,
            clock: &self.clock,
            ids: &mut self.ids,
            bus: &self.bus,
            telemetry: &mut self.telemetry,
        }
    }
}

// The Invoicing adapter is exercised by the module tests and by external callers.
#[allow(dead_code)]
pub(crate) struct Service<'a> {
    ports: Ports<'a>,
}

impl<'a> Service<'a> {
    #[allow(dead_code)]
    pub(crate) fn new(ports: Ports<'a>) -> Self {
        Self { ports }
    }
}

#[allow(dead_code)]
fn command(fields: &[(&str, Json)]) -> Json {
    let mut value = Json::obj();
    for (key, field) in fields {
        value.push(key, field.clone());
    }
    value
}

impl Invoicing for Service<'_> {
    fn issue_invoice(&mut self, command_: IssueInvoice) -> Result<Invoice, AppError> {
        let input = command(&[
            ("sku", Json::str(command_.sku)),
            ("amountMinor", Json::num(command_.amount_minor)),
        ]);
        dispatch("issue_invoice", &mut self.ports, &input).map(|result| result.invoice)
    }

    fn cancel_invoice(&mut self, command_: CancelInvoice) -> Result<Invoice, AppError> {
        let input = command(&[("id", Json::str(command_.id))]);
        dispatch("cancel_invoice", &mut self.ports, &input).map(|result| result.invoice)
    }

    fn add_discount(&mut self, command_: AddDiscount) -> Result<Invoice, AppError> {
        let input = command(&[
            ("id", Json::str(command_.id)),
            ("percent", Json::num(command_.percent)),
        ]);
        dispatch("add_discount", &mut self.ports, &input).map(|result| result.invoice)
    }
}
