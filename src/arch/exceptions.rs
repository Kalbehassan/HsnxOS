use super::timer;

pub const SYS_IPC_SEND: u64 = 1;
pub const SYS_IPC_RECV: u64 = 2;
pub const SYS_CAP_DERIVE: u64 = 3;
pub const SYS_CAP_REVOKE: u64 = 4;
pub const SYS_YIELD: u64 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionFrame {
    pub x: [u64; 31],
    pub sp_el0: u64,
    pub elr_el1: u64,
    pub spsr_el1: u64,
}

pub fn handle_irq() {
    timer::Timer::ack();
    crate::arch::uart::UART.puts("[IRQ] preemption tick\n");
}
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn handle_sync_frame(frame: *const ExceptionFrame) {
    if frame.is_null() {
        crate::arch::uart::UART.puts("[FAULT] invalid exception frame\n");
        return;
    }
    unsafe {
        handle_sync(&*frame);
    }
}

pub fn handle_sync(frame: &ExceptionFrame) {
    let esr: u64;
    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!("mrs {}, esr_el1", out(reg) esr, options(nomem, nostack));
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        esr = 0;
    }
    let ec = (esr >> 26) & 0x3f;
    if ec == 0x15 {
        let svc = frame.x[8];
        let slot = frame.x[0] as usize;
        let valid = slot < 256
            && matches!(
                svc,
                SYS_IPC_SEND | SYS_IPC_RECV | SYS_CAP_DERIVE | SYS_CAP_REVOKE | SYS_YIELD
            );
        if valid {
            crate::arch::uart::UART.puts("[SVC] syscall capability gate accepted\n");
        } else {
            crate::arch::uart::UART.puts("[SVC] denied: invalid syscall or slot\n");
        }
    } else {
        crate::arch::uart::UART.puts("[FAULT] translation/W^X fault contained at EL1\n");
    }
    let _ = frame.elr_el1;
}
