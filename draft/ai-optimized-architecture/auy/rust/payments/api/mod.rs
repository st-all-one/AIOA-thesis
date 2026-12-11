//! Payments exposes exactly one read surface: receipts of issued invoices.
//! It depends on `billing/api` only — never on billing's implementation.

use crate::json::Json;

pub mod receipt;

pub use receipt::{Payments, Receipt};

impl Receipt {
    pub(crate) fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("invoiceId", Json::str(&self.invoice_id));
        value.push("at", Json::str(&self.at));
        value
    }
}
