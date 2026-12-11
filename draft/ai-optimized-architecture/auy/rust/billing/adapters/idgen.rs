//! Identifiers are sequential and owned by the composition root.

use crate::billing::api::IdGen;

pub(crate) struct SequenceIdGen {
    next: u32,
}

impl SequenceIdGen {
    pub(crate) fn starting_at(first: u32) -> Self {
        Self { next: first }
    }
}

impl IdGen for SequenceIdGen {
    fn next(&mut self) -> String {
        let id = format!("INV-{:04}", self.next);
        self.next += 1;
        id
    }
}
