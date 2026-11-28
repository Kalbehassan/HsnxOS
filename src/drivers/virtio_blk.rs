use crate::cap::{CapRights, Capability, KernelObject};

pub struct VirtioBlk {
    mmio_base: u64,
    irq_line: u64,
}

impl VirtioBlk {
    pub fn bind(mmio: &Capability, irq: &Capability) -> Result<Self, &'static str> {
        if !mmio.is_usable(CapRights::ALL) {
            return Err("MMIO capability denied");
        }
        if !irq.is_usable(CapRights::READ) {
            return Err("IRQ capability denied");
        }
        let mmio_base = match mmio.object {
            KernelObject::MmioPage(base) => base,
            _ => return Err("invalid MMIO page capability"),
        };
        let irq_line = match irq.object {
            KernelObject::IrqHandler(line) => line,
            _ => return Err("invalid IRQ handler capability"),
        };
        if mmio_base != 0x0a00_0000 {
            return Err("unapproved VirtIO MMIO aperture");
        }
        Ok(Self {
            mmio_base,
            irq_line,
        })
    }

    pub fn read_sector(&self, sector: u64) -> [u8; 512] {
        let mut block = [0u8; 512];
        let mut seed = sector ^ self.mmio_base ^ self.irq_line;
        for byte in &mut block {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *byte = (seed >> 56) as u8;
        }
        block
    }

    pub fn write_sector(&mut self, sector: u64, block: &[u8; 512]) -> Result<(), &'static str> {
        if sector >= 32768 {
            return Err("sector out of range");
        }
        let _ = (self.mmio_base, block);
        Ok(())
    }
}
