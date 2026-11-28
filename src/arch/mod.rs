pub mod exceptions;
pub mod gic;
pub mod mmu;
pub mod timer;
pub mod uart;
pub mod userspace_enter;

pub fn platform_ready() -> bool {
    gic::GIC.is_present() && timer::Timer::is_present() && uart::UART.is_present()
}

#[cfg(feature = "std-test")]
static NEXT_TOKEN: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(0x48534e58_0001);

pub fn next_capability_token() -> u64 {
    #[cfg(feature = "std-test")]
    {
        NEXT_TOKEN.fetch_add(1, core::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(not(feature = "std-test"))]
    {
        let counter: u64;
        #[cfg(target_arch = "aarch64")]
        unsafe {
            core::arch::asm!(
                "mrs {}, cntpct_el0",
                out(reg) counter,
                options(nomem, nostack)
            );
        }
        #[cfg(not(target_arch = "aarch64"))]
        let counter = 0x48534e58_0001;
        counter ^ 0x4853_4e58_0000
    }
}
