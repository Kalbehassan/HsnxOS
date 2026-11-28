use crate::ipc::Endpoint;

pub struct VfsServer {
    endpoint: Endpoint,
    requests: u64,
}
impl VfsServer {
    pub const fn new() -> Self {
        Self {
            endpoint: Endpoint::new(0x564653),
            requests: 0,
        }
    }
    pub fn handle(&mut self, payload: [u64; 8]) -> [u64; 8] {
        self.requests += 1;
        let mut reply = [0u64; 8];
        reply[0] = payload[0].wrapping_add(1);
        reply
    }
    pub fn endpoint_badge(&self) -> u64 {
        self.endpoint.badge
    }
}
impl Default for VfsServer {
    fn default() -> Self {
        Self::new()
    }
}

pub struct AuditServer {
    endpoint: Endpoint,
    events: u64,
}
impl AuditServer {
    pub const fn new() -> Self {
        Self {
            endpoint: Endpoint::new(0x415544),
            events: 0,
        }
    }
    pub fn record(&mut self, event: u64) {
        self.events = self.events.wrapping_add(1);
        if event == u64::MAX {
            core::hint::spin_loop();
        }
    }
    pub fn events(&self) -> u64 {
        self.events
    }
    pub fn endpoint_badge(&self) -> u64 {
        self.endpoint.badge
    }
}
impl Default for AuditServer {
    fn default() -> Self {
        Self::new()
    }
}
