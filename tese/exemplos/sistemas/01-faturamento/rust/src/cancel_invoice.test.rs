
#[cfg(test)]
mod tests {
    use crate::adapter::Adapter;
    use crate::add_discount::add_discount;
    use crate::cancel_invoice::cancel_invoice;
    use crate::composition::{self, Outcome};
    use crate::issue_invoice::issue_invoice;
    use crate::projection::semantic;

    #[test]
    fn cancellation_preserves_total_and_emits_event() {
        let adapter = Adapter::fixed();
        let (invoice, _) = issue_invoice(&adapter).unwrap();
        let (invoice, _) = add_discount(invoice, 10).unwrap();
        let (next, event) = cancel_invoice(&adapter, invoice).unwrap();
        assert_eq!(next.status, "cancelled");
        assert_eq!(next.total_minor, 22500);
        assert_eq!(event.name, "InvoiceCancelled");
        assert_eq!(event.schema, "event/1");
        assert_eq!(event.order, 2);
        assert_eq!(semantic(&next).status, "saved");
    }

    #[test]
    fn double_cancellation_conflicts() {
        let adapter = Adapter::fixed();
        let (invoice, _) = issue_invoice(&adapter).unwrap();
        let (invoice, _) = cancel_invoice(&adapter, invoice).unwrap();
        assert!(cancel_invoice(&adapter, invoice).is_err());
    }

    #[test]
    fn snapshot_matches_golden() {
        let expected = std::fs::read_to_string("golden/cancel_invoice.json").unwrap();
        match composition::run("cancel_invoice") {
            Outcome::Snapshot(actual) => assert_eq!(actual, expected),
            Outcome::Error(_) => panic!("cancel_invoice must not fail"),
        }
    }
}
