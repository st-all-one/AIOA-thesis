//! Only adapter allowed to name the storage table. Use cases never see SQL.

use crate::billing::api::{AppError, Invoice, Invoices};
use std::collections::BTreeMap;

pub(crate) struct InMemoryInvoices {
    rows: BTreeMap<String, Invoice>,
    table: &'static str,
}

impl InMemoryInvoices {
    pub(crate) fn empty() -> Self {
        Self {
            rows: BTreeMap::new(),
            table: "billing.invoices",
        }
    }

    pub(crate) fn seed(&mut self, invoice: Invoice) {
        self.rows.insert(invoice.id.clone(), invoice);
    }

    pub(crate) fn table(&self) -> &'static str {
        self.table
    }
}

impl Invoices for InMemoryInvoices {
    fn get(&self, id: &str) -> Option<Invoice> {
        self.rows.get(id).cloned()
    }

    fn save(&mut self, invoice: Invoice) -> Result<(), AppError> {
        self.rows.insert(invoice.id.clone(), invoice);
        Ok(())
    }
}
