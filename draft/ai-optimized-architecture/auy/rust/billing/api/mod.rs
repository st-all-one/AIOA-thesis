//! The only public door of `billing`. Everything outside `api/` is crate-private:
//! a reader can learn the module from this file alone, and a writer cannot leak
//! an adapter type into another module's contract.

pub mod doc;
pub mod error;
pub mod event;
pub mod events;
pub mod model;
pub mod ports;

pub use doc::{InvoiceDoc, LineDoc, Node, Policy};
pub use error::AppError;
pub use event::DomainEvent;
#[allow(unused_imports)]
pub use events::EVENTS;
pub use model::{Invoice, Line};
pub use ports::{
    AddDiscount, CancelInvoice, Clock, EventBus, IdGen, Invoicing, Invoices, IssueInvoice, Telemetry,
};
