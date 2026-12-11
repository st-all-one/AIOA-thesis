//! `repo test` surface: the same invariants as `cargo test`, reportable as data.

use crate::billing::api::{AppError, DomainEvent, InvoiceDoc, Policy};
use crate::billing::composition::BillingRuntime;
use crate::billing::use_cases::dispatch;
use crate::json::{self, Json};
use crate::payments::composition::wire;
use crate::tooling::projections::{project, projection_options, ProjectionContext};

fn object(fields: &[(&str, Json)]) -> Json {
    let mut value = Json::obj();
    for (key, field) in fields {
        value.push(key, field.clone());
    }
    value
}

fn check_issue() -> bool {
    let mut runtime = BillingRuntime::empty();
    let input = object(&[("sku", Json::str("A")), ("amountMinor", Json::num(1000))]);
    let mut ports = runtime.ports();
    let result = dispatch("issue_invoice", &mut ports, &input).expect("issue succeeds");
    drop(ports);
    let events = runtime.bus.events();
    let records = runtime.telemetry.records();
    result.invoice.id == "INV-0001"
        && result.invoice.number == "0001"
        && result.invoice.total_minor == 1000
        && result.invoice.status == "issued"
        && events == vec![DomainEvent::InvoiceIssued {
            invoice_id: "INV-0001".to_string(),
            at: "2026-01-02T03:04:05Z".to_string(),
            number: "0001".to_string(),
        }]
        && records.iter().any(|record| record.starts_with("span:billing.issue_invoice"))
        && records.iter().any(|record| record.starts_with("event:billing.issue_invoice"))
}

fn check_ids() -> bool {
    let mut runtime = BillingRuntime::empty();
    let input = object(&[("sku", Json::str("A")), ("amountMinor", Json::num(1000))]);
    let mut ports = runtime.ports();
    let first = dispatch("issue_invoice", &mut ports, &input).expect("first issue");
    let second = dispatch("issue_invoice", &mut ports, &input).expect("second issue");
    first.invoice.id == "INV-0001" && second.invoice.id == "INV-0002"
}

fn check_discount() -> bool {
    let mut runtime = BillingRuntime::empty();
    runtime.seed_invoice("INV-0001", "A", 1000);
    let input = object(&[("id", Json::str("INV-0001")), ("percent", Json::num(10))]);
    let mut ports = runtime.ports();
    let result = dispatch("add_discount", &mut ports, &input).expect("discount succeeds");
    drop(ports);
    result.invoice.total_minor == 900
        && runtime.bus.events()[0].kind() == "DiscountAdded"
        && runtime
            .telemetry
            .records()
            .iter()
            .any(|record| record.starts_with("event:billing.add_discount"))
}

fn check_cancel() -> bool {
    let mut runtime = BillingRuntime::empty();
    runtime.seed_invoice("INV-0001", "A", 1000);
    let input = object(&[("id", Json::str("INV-0001"))]);
    let mut ports = runtime.ports();
    let result = dispatch("cancel_invoice", &mut ports, &input).expect("cancel succeeds");
    drop(ports);
    result.invoice.status == "cancelled" && runtime.bus.events()[0].kind() == "InvoiceCancelled"
}

fn check_payments() -> bool {
    let mut runtime = BillingRuntime::empty();
    let payments = wire(&runtime.bus);
    let input = object(&[("sku", Json::str("A")), ("amountMinor", Json::num(1000))]);
    let mut ports = runtime.ports();
    dispatch("issue_invoice", &mut ports, &input).expect("issue succeeds");
    let receipts = payments.received();
    receipts.len() == 1
        && receipts[0].invoice_id == "INV-0001"
        && receipts[0].at == "2026-01-02T03:04:05Z"
}

fn check_ast() -> bool {
    let mut count = 0usize;
    let doc = InvoiceDoc::new(
        "0001",
        &[crate::billing::api::Line {
            sku: "A".to_string(),
            description: "A".to_string(),
            amount_minor: 1000,
        }],
        Policy::trace_v1(),
    )
    .seal();
    doc.walk(&mut |_| count += 1);
    doc.is_sealed() && count == 2 && doc.policy().id == "trace.v1"
}

fn check_trace_policy() -> bool {
    let doc = InvoiceDoc::new("0001", &[], Policy {
        id: "sealed.v1",
        actor_hash: true,
        redact_pii: true,
    })
    .seal();
    let event = DomainEvent::InvoiceIssued {
        invoice_id: "INV-0001".to_string(),
        at: "2026-01-02T03:04:05Z".to_string(),
        number: "0001".to_string(),
    };
    let context = ProjectionContext {
        doc: &doc,
        event: &event,
        at: "2026-01-02T03:04:05Z",
        actor: "owner@example.invalid",
    };
    let trace = project("trace", &context).expect("trace succeeds");
    let serialized = trace.stringify();
    trace.get("policy").and_then(Json::as_str) == Some("sealed.v1")
        && !serialized.contains("owner@example.invalid")
        && serialized.contains("actorHash")
}

fn check_closed_sets() -> bool {
    let event = DomainEvent::InvoiceIssued {
        invoice_id: "INV-0001".to_string(),
        at: "2026-01-02T03:04:05Z".to_string(),
        number: "0001".to_string(),
    };
    let doc = InvoiceDoc::new("0001", &[], Policy::trace_v1()).seal();
    let context = ProjectionContext {
        doc: &doc,
        event: &event,
        at: "2026-01-02T03:04:05Z",
        actor: "owner@example.invalid",
    };
    let projection_error = project("nope", &context).expect_err("unknown projection fails");
    let mut runtime = BillingRuntime::empty();
    let mut ports = runtime.ports();
    let input = Json::obj();
    let op_error = dispatch("nope", &mut ports, &input).expect_err("unknown op fails");
    projection_error.code == "E_UNMATCHED"
        && op_error.code == "E_UNMATCHED"
        && projection_options() == vec!["json", "summary", "trace", "semantic"]
        && op_error.message.contains("issue_invoice")
}

fn check_structured_error() -> bool {
    let error = AppError::not_found("missing", "repo run op=add_discount", "issue first");
    let value = error.to_json();
    value.get("code").and_then(Json::as_str) == Some("E_NOT_FOUND")
        && value.get("reproduce").and_then(Json::as_str).is_some()
        && value.get("hint").and_then(Json::as_str).is_some()
        && value.get("retryable") == Some(&Json::boolean(false))
}

fn check_json_stability() -> bool {
    let mut value = Json::obj();
    value.push("b", Json::num(2));
    value.push("a", Json::str("x"));
    let first = value.stringify();
    let reparsed = json::parse(&first).expect("valid json");
    first == reparsed.stringify()
}

const CHECKS: &[(&str, fn() -> bool)] = &[
    ("issue.deterministic", check_issue),
    ("ids.sequential", check_ids),
    ("discount.applied", check_discount),
    ("cancel.transition", check_cancel),
    ("payments.listens", check_payments),
    ("ast.sealed_walk", check_ast),
    ("trace.sealed_policy", check_trace_policy),
    ("closed_sets.fail_loud", check_closed_sets),
    ("errors.structured", check_structured_error),
    ("json.byte_stable", check_json_stability),
];

pub(crate) fn run() -> Json {
    let mut cases = Vec::new();
    let mut passed = 0usize;
    for (name, check) in CHECKS {
        let ok = check();
        if ok {
            passed += 1;
        }
        let mut case = Json::obj();
        case.push("name", Json::str(*name));
        case.push("status", Json::str(if ok { "pass" } else { "fail" }));
        cases.push(case);
    }
    let mut value = Json::obj();
    value.push("checks", Json::arr(cases));
    value.push("passed", Json::num(passed as i64));
    value.push("failed", Json::num((CHECKS.len() - passed) as i64));
    value
}
