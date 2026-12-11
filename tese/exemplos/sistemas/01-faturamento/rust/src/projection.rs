
use crate::json;

use crate::contract::{Error, Event, Invoice, Semantic};

pub fn unmatched(operation: &str) -> Result<(), Error> {
    let _ = operation;
    Err(Error {
        code: "unmatched.operation",
        message: "Operação desconhecida.",
        reproduce: "repo run <verb> --json",
        hint: "Operações válidas: issue_invoice, add_discount, cancel_invoice",
        retryable: false,
    })
}

pub fn semantic(invoice: &Invoice) -> Semantic {
    let reais = invoice.total_minor / 100;
    let cents = invoice.total_minor % 100;
    let discount = if invoice.discount_percent > 0 {
        format!(", desconto de {} por cento", invoice.discount_percent)
    } else { String::new() };
    Semantic {
        id: "billing.invoice",
        name: format!("Nota fiscal {}", invoice.id),
        nature: "money",
        value: format!("R$ {reais},{cents:02}"),
        lang: "pt-BR",
        status: "saved",
        alternative: format!("duas linhas{discount}; total {reais} reais"),
    }
}

pub fn projection(invoice: &Invoice) -> String {
    let s = semantic(invoice);
    let trace = ["issue_invoice", "add_discount", "cancel_invoice"]
        .iter()
        .take(match invoice.status {
            "issued" => 1, "discounted" => 2, "cancelled" => 3, _ => 0,
        })
        .map(|s| json::string(s))
        .collect::<Vec<_>>();
    let skus = invoice.lines.iter().map(|l| json::string(&l.sku)).collect::<Vec<_>>();
    json::pretty(json::object(&[
        ("semantic", json::object(&[
            ("id", json::string(s.id)),
            ("name", json::string(&s.name)),
            ("nature", json::string(s.nature)),
            ("value", json::string(&s.value)),
            ("lang", json::string(s.lang)),
            ("status", json::string(s.status)),
            ("alternative", json::string(&s.alternative)),
        ], 4)),
        ("json", json::object(&[
            ("id", json::string(s.id)),
            ("sku", json::array(&skus, 4)),
            ("totalMinor", json::number(invoice.total_minor)),
            ("status", json::string(s.status)),
        ], 4)),
        ("summary", json::string(&format!("{} — {} — salva.", s.name, s.value))),
        ("trace", json::array(&trace, 4)),
    ], 2))
}

pub fn snapshot(invoice: &Invoice, event: &Event, operation: &str) -> String {
    let lines = invoice.lines.iter().map(|l| json::object(&[
        ("sku", json::string(&l.sku)),
        ("qty", json::number(l.qty)),
        ("unitMinor", json::number(l.unit_minor)),
    ], 6)).collect::<Vec<_>>();
    let listeners = event.listeners.iter().map(|s| json::string(s)).collect::<Vec<_>>();
    let projections = projection(invoice);
    let inner = projections.trim_end();
    json::pretty(json::object(&[
        ("operation", json::string(operation)),
        ("invoice", json::object(&[
            ("id", json::string(&invoice.id)),
            ("lines", json::array(&lines, 4)),
            ("subtotalMinor", json::number(invoice.subtotal_minor)),
            ("discountPercent", json::number(invoice.discount_percent)),
            ("totalMinor", json::number(invoice.total_minor)),
            ("status", json::string(invoice.status)),
        ], 2)),
        ("event", json::object(&[
            ("name", json::optional_string(if event.name.is_empty() { None } else { Some(event.name) })),
            ("schema", json::optional_string(if event.schema.is_empty() { None } else { Some(event.schema) })),
            ("listeners", json::array(&listeners, 4)),
            ("order", json::number(event.order)),
        ], 2)),
        ("projections", inner.to_string()),
    ], 0))
}
