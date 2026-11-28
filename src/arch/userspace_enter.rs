use super::mmu::Asid;

pub fn enter_el0(entry: u64, stack: u64, asid: Asid, ttbr0_base: u64) {
    super::mmu::switch_asid(asid, ttbr0_base);
    unsafe {
        core::arch::asm!(
            "msr sp_el0, {sp}",
            "msr elr_el1, {entry}",
            "mov x0, #0",
            "msr spsr_el1, x0",
            "eret",
            entry = in(reg) entry,
            sp = in(reg) stack,
            options(noreturn, nostack)
        );
    }
}
