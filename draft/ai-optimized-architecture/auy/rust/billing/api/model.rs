//! Public data contracts. These are the only shapes other modules may depend on.

use crate::json::Json;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub sku: String,
    pub description: String,
    pub amount_minor: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoice {
    pub id: String,
    pub number: String,
    pub lines: Vec<Line>,
    pub total_minor: i64,
    pub status: &'static str,
}

impl Invoice {
    pub(crate) fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("id", Json::str(&self.id));
        value.push("number", Json::str(&self.number));
        value.push(
            "lines",
            Json::arr(
                self.lines
                    .iter()
                    .map(|line| {
                        let mut item = Json::obj();
                        item.push("sku", Json::str(&line.sku));
                        item.push("description", Json::str(&line.description));
                        item.push("amountMinor", Json::num(line.amount_minor));
                        item
                    })
                    .collect(),
            ),
        );
        value.push("totalMinor", Json::num(self.total_minor));
        value.push("status", Json::str(self.status));
        value
    }
}
