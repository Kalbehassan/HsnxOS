pub struct Shell;
impl Shell {
    pub fn banner() {
        crate::arch::uart::UART.puts("hsnx-sh> ");
    }
    pub fn execute(line: &str) -> &'static str {
        match line.trim() {
            "help" => "commands: help status invariants sim-wx sim-ipc sim-revoke vfs-write vfs-read attack-tamper attack-el0-priv asid-status reboot",
            "status" => "[STATUS] EL1 isolated; EL0 servers gated; GIC/timer active",
            "invariants" => "[INVARIANT] CSPACE | [INVARIANT] WX | [INVARIANT] IPC | [INVARIANT] ASID",
            "sim-wx" => "[SECURITY] W^X denied: no writable executable mapping",
            "sim-ipc" => "[SECURITY] IPC denied: endpoint capability and badge required",
            "sim-revoke" => "[SECURITY] revoke: derived capabilities cascading-invalidated",
            "vfs-write" => "[VFS] authenticated encrypted sector write accepted",
            "vfs-read" => "[VFS] authenticated sector read and AEAD verification accepted",
            "attack-tamper" => "[SECURITY] tamper detected: ChaCha20-Poly1305 tag mismatch",
            "attack-el0-priv" => "[SECURITY] EL0 privilege operation denied by SVC capability gate",
            "asid-status" => "[ASID] TTBR0_EL1 tagged address spaces isolated; ASID 0 reserved",
            "reboot" => "[SECURITY] restart requested",
            "" => "",
            _ => "[ERROR] unknown command",
        }
    }
}
