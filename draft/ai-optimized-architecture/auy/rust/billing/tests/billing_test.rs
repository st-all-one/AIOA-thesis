use crate::billing::api::{AppError, DomainEvent, InvoiceDoc, Invoicing, Policy, EVENTS};
use crate::billing::composition::{BillingRuntime, Service};
use crate::billing::use_cases::dispatch;
use crate::json::{self, Json};
use crate::payments::composition::wire;
use crate::tooling::projections::{project, ProjectionContext, PROJECTIONS};

fn input(fields: &[(&str, Json)]) -> Json {
    let mut value = Json::obj();
    for (key, field) in fields {
        value.push(key, field.clone());
    }
    value
}

#[test]
fn issue_invoice_is_deterministic_and_recorded() {
    let mut runtime = BillingRuntime::empty();
    let payments = wire(&runtime.bus);
    let request = input(&[("sku", Json::str("A")), ("amountMinor", Json::num(1000))]);
    let mut ports = runtime.ports();
    let result = dispatch("issue_invoice", &mut ports, &request).expect("issue succeeds");
    drop(ports);

    assert_eq!(result.invoice.id, "INV-0001");
    assert_eq!(result.invoice.number, "0001");
    assert_eq!(result.invoice.total_minor, 1000);
    assert_eq!(result.invoice.status, "issued");
    assert_eq!(result.invoice.lines[0].description, "A");
    assert_eq!(
        runtime.bus.events(),
        vec![DomainEvent::InvoiceIssued {
            invoice_id: "INV-0001".to_string(),
            at: "2026-01-02T03:04:05Z".to_string(),
            number: "0001".to_string(),
        }]
    );
    let records = runtime.telemetry.records();
    assert!(records
        .iter()
        .any(|record| record.starts_with("span:billing.issue_invoice")));
    assert!(records
        .iter()
        .any(|record| record.starts_with("event:billing.issue_invoice")));
    assert_eq!(payments.received()[0].invoice_id, "INV-0001");
}

#[test]
fn ids_follow_the_injected_generator() {
    let mut runtime = BillingRuntime::empty();
    let request = input(&[("sku", Json::str("A")), ("amountMinor", Json::num(1000))]);
    let mut ports = runtime.ports();
    let first = dispatch("issue_invoice", &mut ports, &request).expect("first");
    let second = dispatch("issue_invoice", &mut ports, &request).expect("second");
    assert_eq!(first.invoice.id, "INV-0001");
    assert_eq!(second.invoice.id, "INV-0002");
}

#[test]
fn sequence_of_discount_and_cancel_uses_the_closed_dispatch() {
    let mut runtime = BillingRuntime::empty();
    let payments = wire(&runtime.bus);
    let issue = input(&[("sku", Json::str("A")), ("amountMinor", Json::num(1000))]);
    let discount = input(&[("id", Json::str("INV-0001")), ("percent", Json::num(10))]);
    let cancel = input(&[("id", Json::str("INV-0001"))]);

    let mut ports = runtime.ports();
    dispatch("issue_invoice", &mut ports, &issue).expect("issue");
    let discounted = dispatch("add_discount", &mut ports, &discount).expect("discount");
    let cancelled = dispatch("cancel_invoice", &mut ports, &cancel).expect("cancel");
    drop(ports);

    assert_eq!(discounted.invoice.total_minor, 900);
    assert_eq!(cancelled.invoice.status, "cancelled");
    assert_eq!(
        runtime
            .bus
            .events()
            .iter()
            .map(|event| event.kind())
            .collect::<Vec<_>>(),
        vec!["InvoiceIssued", "DiscountAdded", "InvoiceCancelled"]
    );
    assert_eq!(payments.received().len(), 1);
}

#[test]
fn invoicing_port_is_implemented_at_the_composition_root() {
    let mut runtime = BillingRuntime::empty();
    let mut service = Service::new(runtime.ports());
    let invoice = service
        .issue_invoice(crate::billing::api::IssueInvoice {
            sku: "A".to_string(),
            amount_minor: 1000,
        })
        .expect("issue through port");
    assert_eq!(invoice.id, "INV-0001");
}

#[test]
fn unknown_operations_and_projections_fail_loud() {
    let mut runtime = BillingRuntime::empty();
    let mut ports = runtime.ports();
    let error = dispatch("nope", &mut ports, &Json::obj()).expect_err("unmatched op");
    assert_eq!(error.code, "E_UNMATCHED");
    assert!(error.message.contains("issue_invoice"));
    assert!(error.hint.unwrap_or_default().contains("suggestion"));

    let doc = InvoiceDoc::new("0001", &[], Policy::trace_v1()).seal();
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
    let error = project("nope", &context).expect_err("unmatched projection");
    assert_eq!(error.code, "E_UNMATCHED");
    assert_eq!(
        PROJECTIONS.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec!["json", "summary", "trace", "semantic"]
    );
}

#[test]
fn semantic_projection_is_deterministic_and_pii_free() {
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
    let event = DomainEvent::InvoiceIssued {
        invoice_id: "INV-0001".to_string(),
        at: "2026-01-02T03:04:05Z".to_string(),
        number: "0001".to_string(),
    };
    let make_context = |actor: &'static str| ProjectionContext {
        doc: &doc,
        event: &event,
        at: "2026-01-02T03:04:05Z",
        actor,
    };

    let first = project("semantic", &make_context("alice@example.invalid")).expect("semantic");
    let second = project("semantic", &make_context("bob@example.invalid")).expect("semantic");
    let bytes = first.stringify();
    assert_eq!(bytes, second.stringify());
    assert_eq!(json::parse(&bytes).expect("valid json").stringify(), bytes);
    assert!(!bytes.contains("alice@example.invalid"));
    assert!(!bytes.contains("bob@example.invalid"));

    let nodes = first.get("nodes").and_then(Json::as_arr).expect("nodes");
    assert_eq!(nodes.len(), 2);
    for (index, node) in nodes.iter().enumerate() {
        for field in ["id", "name", "nature", "value", "lang"] {
            assert!(node.get(field).and_then(Json::as_str).is_some(), "{} em {}", field, index);
        }
        assert_eq!(node.get("lang").and_then(Json::as_str), Some("pt-BR"));
    }
    assert_eq!(nodes[0].get("nature").and_then(Json::as_str), Some("invoice"));
    assert_eq!(nodes[1].get("nature").and_then(Json::as_str), Some("line"));
}

#[test]
fn ast_is_sealed_and_replay_uses_the_sealed_policy() {
    let mut nodes = 0usize;
    let doc = InvoiceDoc::new(
        "0001",
        &[crate::billing::api::Line {
            sku: "A".to_string(),
            description: "A".to_string(),
            amount_minor: 1000,
        }],
        Policy {
            id: "sealed.v1",
            actor_hash: true,
            redact_pii: true,
        },
    )
    .seal();
    doc.walk(&mut |_| nodes += 1);
    assert!(doc.is_sealed());
    assert_eq!(nodes, 2);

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
    let trace = project("trace", &context).expect("trace");
    let serialized = trace.stringify();
    assert_eq!(trace.get("policy").and_then(Json::as_str), Some("sealed.v1"));
    assert!(!serialized.contains("owner@example.invalid"));
    assert!(serialized.contains("actorHash"));
    assert_eq!(json::parse(&serialized).expect("valid").stringify(), serialized);
}

#[test]
fn generated_event_catalog_is_the_closed_set() {
    assert_eq!(
        EVENTS,
        &["DiscountAdded", "InvoiceCancelled", "InvoiceIssued"]
    );
}

#[test]
fn errors_are_structured() {
    let error: AppError = AppError::invalid("bad", "repo --json run op=issue_invoice", "fix input");
    let value = error.to_json();
    assert_eq!(value.get("code").and_then(Json::as_str), Some("E_INVALID"));
    assert!(value.get("reproduce").and_then(Json::as_str).is_some());
    assert!(value.get("hint").and_then(Json::as_str).is_some());
    assert_eq!(value.get("retryable"), Some(&Json::boolean(false)));
}
