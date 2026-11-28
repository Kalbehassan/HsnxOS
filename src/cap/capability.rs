#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapRights {
    pub read: bool,
    pub write: bool,
    pub grant: bool,
}
impl CapRights {
    pub const ALL: Self = Self {
        read: true,
        write: true,
        grant: true,
    };
    pub const READ: Self = Self {
        read: true,
        write: false,
        grant: false,
    };
    pub fn derivation(rights: Self) -> Option<Self> {
        Some(Self {
            read: rights.read,
            write: rights.write,
            grant: rights.grant,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KernelObject {
    Untyped,
    Endpoint(u64),
    Frame(u64),
    PageTable(u64),
    Tcb(u64),
    IoPort(u64),
    MmioPage(u64),
    IrqHandler(u64),
}

#[derive(Clone, Copy, Debug)]
pub struct Capability {
    token: u64,
    pub object: KernelObject,
    pub rights: CapRights,
    pub badge: u64,
    generation: u64,
    pub revoked: bool,
    revoke_root: u64,
}

impl Capability {
    pub fn mint(object: KernelObject, rights: CapRights) -> Self {
        let token = crate::arch::next_capability_token();
        Self {
            token,
            object,
            rights,
            badge: token ^ 0x5a5a_5a5a_5a5a_5a5a,
            generation: 1,
            revoked: false,
            revoke_root: token,
        }
    }
    pub fn token(&self) -> u64 {
        self.token
    }
    pub fn revoke_root(&self) -> u64 {
        self.revoke_root
    }
    pub fn is_usable(&self, required: CapRights) -> bool {
        !self.revoked
            && (!required.read || self.rights.read)
            && (!required.write || self.rights.write)
            && (!required.grant || self.rights.grant)
    }
    pub fn derive(&self, badge: u64, rights: CapRights) -> Option<Self> {
        if self.revoked || !self.rights.grant {
            return None;
        }
        let rights = CapRights::derivation(rights)?;
        if (rights.read && !self.rights.read)
            || (rights.write && !self.rights.write)
            || (rights.grant && !self.rights.grant)
        {
            return None;
        }
        Some(Self {
            token: crate::arch::next_capability_token(),
            object: self.object,
            rights,
            badge,
            generation: self.generation + 1,
            revoked: false,
            revoke_root: self.revoke_root,
        })
    }
}

pub type BadgedPayload = ([u64; 8], u64);
