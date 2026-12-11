#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub invoice_id: String,
    pub at: String,
}

pub trait Payments {
    fn received(&self) -> Vec<Receipt>;
}
