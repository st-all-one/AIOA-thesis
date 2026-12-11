
use crate::contract::{Error, Event, Invoice};

pub fn add_discount(invoice: Invoice, percent: i64) -> Result<(Invoice, Event), Error> {
    if !(0..=100).contains(&percent) {
        return Err(Error {
            code: "invalid.discount",
            message: "Desconto fora do intervalo.",
            reproduce: "repo run add_discount --json",
            hint: "Informe um percentual entre 0 e 100",
            retryable: false,
        });
    }
    let total = invoice.subtotal_minor * (100 - percent) / 100;
    let mut next = invoice;
    next.discount_percent = percent;
    next.total_minor = total;
    next.status = "discounted";
    Ok((next, Event { name: "", schema: "", listeners: vec![], order: 0 }))
}
