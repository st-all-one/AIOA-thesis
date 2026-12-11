use crate::adapter::InjectedPorts;
use crate::contract::Port;

pub fn ports() -> impl Port {
    InjectedPorts
}
