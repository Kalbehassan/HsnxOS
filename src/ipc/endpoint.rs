use crate::cap::cspace::CSpace;

#[derive(Clone, Copy, Debug)]
pub struct IpcMessage {
    pub badge: u64,
    pub payload: [u64; 8],
}

pub struct Endpoint {
    sender_cspace: Option<CSpace>,
    pub badge: u64,
    message: Option<IpcMessage>,
    sends: u64,
}

impl Endpoint {
    pub const fn new(badge: u64) -> Self {
        Self {
            sender_cspace: None,
            badge,
            message: None,
            sends: 0,
        }
    }
    pub fn send(
        &mut self,
        sender: &CSpace,
        capability_slot: usize,
        payload: [u64; 8],
    ) -> Result<(), &'static str> {
        sender
            .lookup(capability_slot, crate::cap::CapRights::READ)
            .ok_or("send capability denied")?;
        self.message = Some(IpcMessage {
            badge: self.badge,
            payload,
        });
        self.sender_cspace = Some(sender.clone());
        self.sends = self.sends.wrapping_add(1);
        Ok(())
    }
    pub fn receive(&mut self) -> Option<IpcMessage> {
        let message = self.message.take();
        if message.is_some() {
            self.sender_cspace = None;
        }
        message
    }
    pub fn sends(&self) -> u64 {
        self.sends
    }
}
