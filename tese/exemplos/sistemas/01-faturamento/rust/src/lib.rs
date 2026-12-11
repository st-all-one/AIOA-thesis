
pub mod adapter;
pub mod add_discount;
pub mod cancel_invoice;
pub mod composition;
pub mod contract;
pub mod issue_invoice;
pub mod json;
pub mod projection;

pub use composition::{error_json, run, Outcome};
pub use contract::{Error, Event, Invoice, Line, Semantic, FIXED_CLOCK, FIXED_ID, OPERATIONS};
pub use projection::{projection, semantic, snapshot, unmatched};

#[cfg(test)]
#[path = "issue_invoice.test.rs"]
mod issue_invoice_test;

#[cfg(test)]
#[path = "add_discount.test.rs"]
mod add_discount_test;

#[cfg(test)]
#[path = "cancel_invoice.test.rs"]
mod cancel_invoice_test;
