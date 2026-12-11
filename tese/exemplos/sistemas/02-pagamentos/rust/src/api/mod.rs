use crate::json::Json;
pub const SCHEMA: &str = contract::SCHEMA;
pub const EVENT: &str = contract::EVENT;
pub const OPERATION: &str = contract::OPERATION;
pub mod contract;

pub use contract::{
    AppError, Clock, Event, IdGen, InvoiceIssued, Listener, Receipt, Receipts, Semantic, event_id,
    record_received, unmatched,
};

impl Semantic {
    pub fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("id", Json::str(&self.id));
        value.push("name", Json::str(&self.name));
        value.push("nature", Json::str(&self.nature));
        value.push("value", Json::str(&self.value));
        value.push("lang", Json::str(&self.lang));
        value.push("status", Json::str(&self.status));
        value.push("alternative", Json::str(&self.alternative));
        value
    }
}

impl AppError {
    pub fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("code", Json::str(&self.code));
        value.push("message", Json::str(&self.message));
        value.push("reproduce", Json::str(&self.reproduce));
        value.push("hint", Json::str(&self.hint));
        value.push("retryable", Json::boolean(self.retryable));
        value
    }
}
