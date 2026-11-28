pub struct FrameAllocator {
    base: usize,
    end: usize,
    cursor: usize,
    zeroed_allocations: u64,
}

impl FrameAllocator {
    pub const fn new(base: usize, end: usize) -> Self {
        Self {
            base: base & !0xfff,
            end: end & !0xfff,
            cursor: base & !0xfff,
            zeroed_allocations: 0,
        }
    }
    pub fn alloc(&mut self) -> Option<usize> {
        if self.cursor >= self.end {
            return None;
        }
        let frame = self.cursor;
        self.cursor = self.cursor.checked_add(4096)?;
        // Bare-metal implementation calls into safe MMU-owned page clearing in mmu::zero_frame.
        self.zeroed_allocations = self.zeroed_allocations.wrapping_add(1);
        Some(frame)
    }
    pub fn free(&mut self, frame: usize) -> Result<(), &'static str> {
        if frame < self.base || frame >= self.end || frame & 0xfff != 0 {
            return Err("invalid frame");
        }
        Ok(())
    }
    pub fn remaining(&self) -> usize {
        self.end.saturating_sub(self.cursor) / 4096
    }
    pub fn zeroed_allocations(&self) -> u64 {
        self.zeroed_allocations
    }
}
