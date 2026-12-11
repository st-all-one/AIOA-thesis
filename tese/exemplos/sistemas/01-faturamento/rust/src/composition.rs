
use crate::adapter::Adapter;
use crate::contract::{Error, Event, Invoice};
use crate::{add_discount, cancel_invoice, issue_invoice};
use crate::projection::{snapshot, unmatched};

pub enum Outcome {
    Snapshot(String),
    Error(Error),
}

pub fn run(operation: &str) -> Outcome {
    let adapter = Adapter::fixed();
    let result: Result<(Invoice, Event), Error> = match operation {
        "issue_invoice" => issue_invoice::issue_invoice(&adapter),
        "add_discount" => {
            let (invoice, _) = match issue_invoice::issue_invoice(&adapter) {
                Ok(v) => v,
                Err(e) => return Outcome::Error(e),
            };
            add_discount::add_discount(invoice, 10)
        }
        "cancel_invoice" => {
            let (invoice, _) = match issue_invoice::issue_invoice(&adapter) {
                Ok(v) => v,
                Err(e) => return Outcome::Error(e),
            };
            let (invoice, _) = match add_discount::add_discount(invoice, 10) {
                Ok(v) => v,
                Err(e) => return Outcome::Error(e),
            };
            cancel_invoice::cancel_invoice(&adapter, invoice)
        }
        other => return Outcome::Error(unmatched(other).unwrap_err()),
    };
    match result {
        Ok((invoice, event)) => Outcome::Snapshot(snapshot(&invoice, &event, operation)),
        Err(e) => Outcome::Error(e),
    }
}

pub fn error_json(e: &Error) -> String {
    crate::json::pretty(crate::json::object(&[
        ("code", crate::json::string(e.code)),
        ("message", crate::json::string(e.message)),
        ("reproduce", crate::json::string(e.reproduce)),
        ("hint", crate::json::string(e.hint)),
        ("retryable", if e.retryable { "true".into() } else { "false".into() }),
    ], 0))
}
