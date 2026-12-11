use crate::contract::Port;

pub struct InjectedPorts;

impl Port for InjectedPorts {
    fn now(&self) -> &'static str {
        "fixed"
    }

    fn new_id(&self) -> &'static str {
        "fixed"
    }

    fn emit(&self, _event: &str) {}
}
