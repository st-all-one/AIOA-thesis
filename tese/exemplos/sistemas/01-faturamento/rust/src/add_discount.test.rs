
#[cfg(test)]
mod tests {
    use crate::adapter::Adapter;
    use crate::add_discount::add_discount;
    use crate::composition::{self, Outcome};
    use crate::issue_invoice::issue_invoice;
    use crate::projection::semantic;

    #[test]
    fn ten_percent_discount_yields_22500_minor() {
        let adapter = Adapter::fixed();
        let (invoice, _) = issue_invoice(&adapter).unwrap();
        let (next, event) = add_discount(invoice, 10).unwrap();
        assert_eq!(next.total_minor, 22500);
        assert_eq!(next.discount_percent, 10);
        assert_eq!(next.status, "discounted");
        assert_eq!(event.order, 0);
        assert_eq!(semantic(&next).value, "R$ 225,00");
    }

    #[test]
    fn out_of_range_discount_fails_loud() {
        let adapter = Adapter::fixed();
        let (invoice, _) = issue_invoice(&adapter).unwrap();
        assert!(add_discount(invoice, 101).is_err());
    }

    #[test]
    fn snapshot_matches_golden() {
        let expected = std::fs::read_to_string("golden/add_discount.json").unwrap();
        match composition::run("add_discount") {
            Outcome::Snapshot(actual) => assert_eq!(actual, expected),
            Outcome::Error(_) => panic!("add_discount must not fail"),
        }
    }
}
