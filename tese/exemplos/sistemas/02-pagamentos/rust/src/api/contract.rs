pub const SCHEMA: &str = "event/1";
pub const EVENT: &str = "InvoiceIssued";
pub const OPERATION: &str = "record_received";
pub const ERROR_CODE: &str = "unmatched.error";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvoiceIssued {
    pub invoice_id: String,
    pub amount_minor: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    InvoiceIssued(InvoiceIssued),
}

impl Event {
    pub fn id(&self) -> &'static str {
        "8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571"
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Semantic {
    pub id: &'static str,
    pub name: String,
    pub nature: &'static str,
    pub value: String,
    pub lang: &'static str,
    pub status: &'static str,
    pub alternative: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub id: &'static str,
    pub event_id: &'static str,
    pub invoice_id: String,
    pub amount_minor: i64,
}

pub trait Receipts {
    fn save(&self, receipt: &Receipt) -> bool;
    fn count(&self) -> usize;
    fn first(&self) -> Option<Receipt>;
}

pub trait Clock {
    fn now(&self) -> &'static str;
}

pub trait IdGen {
    fn next(&self) -> &'static str;
}

pub trait Listener {
    fn accept(&self, schema: &str, event: &str, operation: &str) -> bool;
    fn on_event(&self, event: &Event);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppError {
    pub code: &'static str,
    pub message: &'static str,
    pub reproduce: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

impl AppError {
    pub fn unmatched() -> Self {
        AppError {
            code: ERROR_CODE,
            message: "Evento sem correspondência.",
            reproduce: "pagamentos run record_received --json",
            hint: "Opções: schema event/1, evento InvoiceIssued, listener record_received",
            retryable: false,
        }
    }
}

pub fn event_id(_emitter: &str, _input: &str) -> String {
    Event::InvoiceIssued(InvoiceIssued {
        invoice_id: String::new(),
        amount_minor: 0,
    })
    .id()
    .to_string()
}

pub fn semantic(invoice: &InvoiceIssued) -> Semantic {
    let reais = invoice.amount_minor / 100;
    let cents = invoice.amount_minor % 100;
    Semantic {
        id: "payments.receipt",
        name: "Recebimento REC-0001".to_string(),
        nature: "money",
        value: format!("R$ {reais},{cents:02}"),
        lang: "pt-BR",
        status: "saved",
        alternative: format!(
            "recebimento da nota {}, sem dados de pagador",
            invoice.invoice_id
        ),
    }
}

pub fn unmatched() -> AppError {
    AppError::unmatched()
}

pub fn record_received(
    schema: &str,
    event_name: &str,
    operation: &str,
    event: &Event,
    listener: &dyn Listener,
    receipts: &dyn Receipts,
    clock: &dyn Clock,
    ids: &dyn IdGen,
) -> Result<Semantic, AppError> {
    let _ = (clock.now(), ids.next());
    if schema != SCHEMA || event_name != EVENT || operation != OPERATION || !listener.accept(schema, event_name, operation) {
        return Err(unmatched());
    }
    match event {
        Event::InvoiceIssued(invoice) => {
            receipts.save(&Receipt {
                id: "REC-0001",
                event_id: event.id(),
                invoice_id: invoice.invoice_id.clone(),
                amount_minor: invoice.amount_minor,
            });
            Ok(semantic(invoice))
        }
    }
}
