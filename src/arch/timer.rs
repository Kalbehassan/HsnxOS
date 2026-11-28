pub struct Timer;
impl Timer {
    pub fn arm(ticks: u64) {
        #[cfg(target_arch = "aarch64")]
        unsafe {
            core::arch::asm!(
                "msr cntp_tval_el0, {}",
                "msr cntp_ctl_el0, {}",
                in(reg) ticks,
                in(reg) 1u64,
                options(nostack)
            );
        }
        #[cfg(not(target_arch = "aarch64"))]
        let _ = ticks;
    }
    pub fn is_present() -> bool {
        true
    }
    pub fn ack() {
        #[cfg(target_arch = "aarch64")]
        unsafe {
            core::arch::asm!("msr cntp_tval_el0, xzr", options(nostack));
        }
    }
}
