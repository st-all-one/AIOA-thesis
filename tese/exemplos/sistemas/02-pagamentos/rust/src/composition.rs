use crate::adapters::{DeclaredListener, EventBus, FixedClock, FixedIds, MemoryReceipts};
use crate::api::{Event, Receipts, record_received, unmatched};
use crate::json::Json;
use std::rc::Rc;

pub struct Runtime {
    pub bus: EventBus,
    pub receipts: Rc<MemoryReceipts>,
    clock: Rc<FixedClock>,
    ids: Rc<FixedIds>,
    listener: Rc<DeclaredListener>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            bus: EventBus::default(),
            receipts: Rc::new(MemoryReceipts::default()),
            clock: Rc::new(FixedClock),
            ids: Rc::new(FixedIds),
            listener: Rc::new(DeclaredListener),
        }
    }
}

impl Runtime {
    pub fn wired() -> Self {
        let mut runtime = Self::default();
        let listener = runtime.listener.clone();
        let receipts = runtime.receipts.clone();
        let clock = runtime.clock.clone();
        let ids = runtime.ids.clone();
        runtime.bus.subscribe(Box::new(move |event| {
            let _ = record_received(
                "event/1",
                "InvoiceIssued",
                "record_received",
                event,
                listener.as_ref(),
                receipts.as_ref(),
                clock.as_ref(),
                ids.as_ref(),
            );
        }));
        runtime
    }

    pub fn dispatch(
        &self,
        schema: &str,
        event_name: &str,
        operation: &str,
        event: &Event,
    ) -> Result<Json, crate::api::AppError> {
        let value = record_received(
            schema,
            event_name,
            operation,
            event,
            self.listener.as_ref(),
            self.receipts.as_ref(),
            self.clock.as_ref(),
            self.ids.as_ref(),
        )?;
        Ok(value.to_json())
    }

    pub fn unmatched_json(&self) -> Json {
        unmatched().to_json()
    }
}
