
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub sku: String,
    pub qty: i64,
    pub unit_minor: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Invoice {
    pub id: String,
    pub lines: Vec<Line>,
    pub subtotal_minor: i64,
    pub discount_percent: i64,
    pub total_minor: i64,
    pub status: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub name: &'static str,
    pub schema: &'static str,
    pub listeners: Vec<&'static str>,
    pub order: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Semantic {
    pub id: &'static str,
    pub name: String,
    pub nature: &'static str,
    pub value: String,
    pub lang: &'static str,
    pub status: &'static str,
    pub alternative: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub code: &'static str,
    pub message: &'static str,
    pub reproduce: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

pub const OPERATIONS: [&str; 3] = ["issue_invoice", "add_discount", "cancel_invoice"];
pub const FIXED_ID: &str = "INV-0001";
pub const FIXED_CLOCK: &str = "2026-01-01T00:00:00Z";
