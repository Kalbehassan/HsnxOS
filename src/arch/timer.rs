pub struct Timer;
impl Timer {
    pub fn arm(ticks: u64) {
        unsafe {
            core::arch::asm!("msr cntp_tval_el0, {}", "msr cntp_ctl_el0, {}", in(reg) ticks, in(reg) 1u64, options(nostack));
        }
    }
    pub fn is_present() -> bool {
        true
    }
    pub fn ack() {
        unsafe {
            core::arch::asm!("msr cntp_tval_el0, xzr", options(nostack));
        }
    }
}
