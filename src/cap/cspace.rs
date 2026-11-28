use super::capability::{CapRights, Capability, KernelObject};

const SLOTS: usize = 256;

#[derive(Clone)]
pub struct CSpace {
    slots: [Option<Capability>; SLOTS],
    depth: u64,
}

impl CSpace {
    pub const fn new() -> Self {
        Self {
            slots: [None; SLOTS],
            depth: 0,
        }
    }
    pub fn install(&mut self, slot: usize, cap: Capability) -> Result<(), &'static str> {
        if slot >= SLOTS {
            return Err("slot out of range");
        }
        if self.slots[slot].is_some() {
            return Err("slot occupied");
        }
        self.slots[slot] = Some(cap);
        Ok(())
    }
    pub fn lookup(&self, slot: usize, required: CapRights) -> Option<&Capability> {
        let cap = self.slots.get(slot)?.as_ref()?;
        cap.is_usable(required).then_some(cap)
    }
    pub fn derive(
        &mut self,
        source: usize,
        destination: usize,
        badge: u64,
        rights: CapRights,
    ) -> Result<(), &'static str> {
        if destination >= SLOTS || self.slots[destination].is_some() {
            return Err("invalid destination");
        }
        let derived = self
            .lookup(source, CapRights::READ)
            .ok_or("invalid source")?
            .derive(badge, rights)
            .ok_or("derive denied")?;
        self.slots[destination] = Some(derived);
        self.depth = self.depth.wrapping_add(1);
        Ok(())
    }
    pub fn revoke(&mut self, source: usize) -> Result<(), &'static str> {
        let root = self
            .lookup(source, CapRights::READ)
            .ok_or("invalid capability")?
            .revoke_root();
        for candidate in self.slots.iter_mut().flatten() {
            if candidate.revoke_root() == root {
                candidate.revoked = true;
            }
        }
        Ok(())
    }
    pub fn populate_bootstrap(&mut self) -> Result<(), &'static str> {
        self.install(0, Capability::mint(KernelObject::Untyped, CapRights::ALL))?;
        self.install(
            1,
            Capability::mint(KernelObject::Endpoint(1), CapRights::ALL),
        )?;
        self.install(2, Capability::mint(KernelObject::Frame(0), CapRights::ALL))?;
        Ok(())
    }
    pub fn depth(&self) -> u64 {
        self.depth
    }
}

impl Default for CSpace {
    fn default() -> Self {
        Self::new()
    }
}
