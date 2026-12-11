//! Ports are the explicit seam: use cases receive them, never construct them.
//! The composition root is the only place allowed to build concrete adapters.

use crate::billing::api::{AppError, DomainEvent, Invoice};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssueInvoice {
    pub sku: String,
    pub amount_minor: i64,
}

// Command shapes are consumed by callers of `Invoicing`, not by the CLI path.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelInvoice {
    pub id: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddDiscount {
    pub id: String,
    pub percent: i64,
}

pub trait Clock {
    fn now(&self) -> &'static str;
}

pub trait IdGen {
    fn next(&mut self) -> String;
}

pub trait Invoices {
    fn get(&self, id: &str) -> Option<Invoice>;
    fn save(&mut self, invoice: Invoice) -> Result<(), AppError>;
}

pub trait EventBus {
    fn publish(&self, event: DomainEvent);
    fn subscribe(&self, handler: Box<dyn Fn(&DomainEvent) + 'static>);
}

pub trait Telemetry {
    fn span(&self, name: &str, fields: &[(&str, &str)]);
    fn log_event(&self, name: &str, fields: &[(&str, &str)]);
}

#[allow(dead_code)]
pub trait Invoicing {
    fn issue_invoice(&mut self, command: IssueInvoice) -> Result<Invoice, AppError>;
    fn cancel_invoice(&mut self, command: CancelInvoice) -> Result<Invoice, AppError>;
    fn add_discount(&mut self, command: AddDiscount) -> Result<Invoice, AppError>;
}
