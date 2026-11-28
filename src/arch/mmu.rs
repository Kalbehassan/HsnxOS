#[derive(Clone, Copy)]
pub enum Mapping {
    Rx,
    Ro,
    Rw,
    El0Rx,
    El0Ro,
    El0Rw,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Asid(pub u16);

impl Asid {
    pub const fn new(value: u16) -> Option<Self> {
        if value == 0 || value > 0xfffe {
            None
        } else {
            Some(Self(value))
        }
    }
}

pub fn switch_asid(asid: Asid, table_base: u64) {
    let ttbr0 = ((asid.0 as u64) << 48) | (table_base & 0x0000_ffff_ffff_f000);
    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!(
            "msr ttbr0_el1, {}",
            "isb",
            "tlbi vmalle1",
            "dsb nsh",
            "isb",
            in(reg) ttbr0,
            options(nostack)
        );
    }
    #[cfg(not(target_arch = "aarch64"))]
    let _ = ttbr0;
}

#[derive(Clone, Copy)]
pub struct PageTableEntry(u64);
impl PageTableEntry {
    pub const fn new() -> Self {
        Self(0)
    }
    pub fn map(frame: u64, mapping: Mapping) -> Self {
        let mut bits = (frame & 0x000f_ffff_ffff_f000) | 0x405 | (1 << 10);
        match mapping {
            Mapping::Rx => bits |= 0,
            Mapping::Ro => bits |= 1 << 54,
            Mapping::Rw => bits |= (1 << 54) | (1 << 53),
            Mapping::El0Rx => bits |= (1 << 54) | (1 << 53) | (1 << 7),
            Mapping::El0Ro => bits |= (1 << 54) | (1 << 53) | (1 << 7) | (1 << 6),
            Mapping::El0Rw => bits |= (1 << 54) | (1 << 53),
        }
        Self(bits)
    }
    pub fn writable(&self) -> bool {
        self.0 & (1 << 7) != 0
    }
    pub fn executable(&self) -> bool {
        self.0 & ((1 << 54) | (1 << 53)) == 0
    }
}

impl Default for PageTableEntry {
    fn default() -> Self {
        Self::new()
    }
}

pub fn enforce_wx(entry: &PageTableEntry) -> bool {
    !(entry.writable() && entry.executable())
}
pub fn zero_frame(frame: usize) {
    unsafe {
        core::ptr::write_bytes(frame as *mut u8, 0, 4096);
    }
}
