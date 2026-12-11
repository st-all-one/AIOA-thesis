
#[cfg(test)]
mod tests {
    use crate::adapter::Adapter;
    use crate::composition::{self, Outcome};
    use crate::issue_invoice::issue_invoice;
    use crate::projection::semantic;

    #[test]
    fn issues_fixed_invoice_with_two_lines() {
        let adapter = Adapter::fixed();
        let (invoice, event) = issue_invoice(&adapter).unwrap();
        assert_eq!(invoice.id, "INV-0001");
        assert_eq!(invoice.subtotal_minor, 25000);
        assert_eq!(invoice.total_minor, 25000);
        assert_eq!(invoice.status, "issued");
        assert_eq!(event.name, "InvoiceIssued");
        assert_eq!(event.schema, "event/1");
        assert_eq!(event.listeners, vec!["payments.record_received"]);
        assert_eq!(event.order, 1);
        assert_eq!(adapter.clock, "2026-01-01T00:00:00Z");
    }

    #[test]
    fn snapshot_matches_golden() {
        let expected = std::fs::read_to_string("golden/issue_invoice.json").unwrap();
        match composition::run("issue_invoice") {
            Outcome::Snapshot(actual) => assert_eq!(actual, expected),
            Outcome::Error(_) => panic!("issue_invoice must not fail"),
        }
    }

    #[test]
    fn semantic_is_canonical() {
        let adapter = Adapter::fixed();
        let (invoice, _) = issue_invoice(&adapter).unwrap();
        let s = semantic(&invoice);
        assert_eq!(s.id, "billing.invoice");
        assert_eq!(s.value, "R$ 250,00");
        assert_eq!(s.lang, "pt-BR");
        assert_eq!(s.status, "saved");
        assert_eq!(s.alternative, "duas linhas; total 250 reais");
    }
}
