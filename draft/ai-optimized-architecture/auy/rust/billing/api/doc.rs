//! Immutable construction AST. `seal()` freezes the tree; the trace policy is
//! captured at construction, so a replay cannot quietly change the rules.

use crate::billing::api::Line;
use crate::json::Json;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub id: &'static str,
    pub actor_hash: bool,
    pub redact_pii: bool,
}

impl Policy {
    pub fn trace_v1() -> Self {
        Self {
            id: "trace.v1",
            actor_hash: true,
            redact_pii: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvoiceDoc {
    kind: &'static str,
    number: String,
    lines: Vec<LineDoc>,
    sealed: bool,
    policy: Policy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineDoc {
    kind: &'static str,
    sku: String,
    description: String,
    amount_minor: i64,
}

impl LineDoc {
    pub fn kind(&self) -> &'static str {
        self.kind
    }
    pub fn sku(&self) -> &str {
        &self.sku
    }
    pub fn description(&self) -> &str {
        &self.description
    }
    pub fn amount_minor(&self) -> i64 {
        self.amount_minor
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Node<'a> {
    Invoice(&'a InvoiceDoc),
    Line(&'a LineDoc),
}

impl InvoiceDoc {
    pub fn new(number: &str, lines: &[Line], policy: Policy) -> Self {
        Self {
            kind: "invoice",
            number: number.to_string(),
            lines: lines
                .iter()
                .map(|line| LineDoc {
                    kind: "line",
                    sku: line.sku.clone(),
                    description: line.description.clone(),
                    amount_minor: line.amount_minor,
                })
                .collect(),
            sealed: false,
            policy,
        }
    }

    pub fn seal(self) -> Self {
        Self { sealed: true, ..self }
    }

    pub fn is_sealed(&self) -> bool {
        self.sealed
    }

    pub fn kind(&self) -> &'static str {
        self.kind
    }

    pub fn number(&self) -> &str {
        &self.number
    }

    pub fn lines(&self) -> &[LineDoc] {
        &self.lines
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    pub fn walk(&self, visit: &mut impl FnMut(Node<'_>)) {
        visit(Node::Invoice(self));
        for line in &self.lines {
            visit(Node::Line(line));
        }
    }

    pub(crate) fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("kind", Json::str(self.kind));
        value.push("number", Json::str(&self.number));
        value.push(
            "lines",
            Json::arr(
                self.lines
                    .iter()
                    .map(|line| {
                        let mut item = Json::obj();
                        item.push("kind", Json::str(line.kind));
                        item.push("sku", Json::str(&line.sku));
                        item.push("description", Json::str(&line.description));
                        item.push("amountMinor", Json::num(line.amount_minor));
                        item
                    })
                    .collect(),
            ),
        );
        value
    }
}
