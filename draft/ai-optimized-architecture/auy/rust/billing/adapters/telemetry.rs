//! Recording telemetry makes observability assertable in a plain unit test.

use crate::billing::api::Telemetry;
use std::cell::RefCell;

pub(crate) struct RecordingTelemetry {
    records: RefCell<Vec<String>>,
}

impl RecordingTelemetry {
    pub(crate) fn empty() -> Self {
        Self {
            records: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn records(&self) -> Vec<String> {
        self.records.borrow().clone()
    }
}

impl Telemetry for RecordingTelemetry {
    fn span(&self, name: &str, fields: &[(&str, &str)]) {
        let mut record = format!("span:{}", name);
        for (key, value) in fields {
            record.push_str(&format!("|{}={}", key, value));
        }
        self.records.borrow_mut().push(record);
    }

    fn log_event(&self, name: &str, fields: &[(&str, &str)]) {
        let mut record = format!("event:{}", name);
        for (key, value) in fields {
            record.push_str(&format!("|{}={}", key, value));
        }
        self.records.borrow_mut().push(record);
    }
}
