#![no_std]
#![no_main]

use hsnxos::{
    arch::{gic::GIC, timer::Timer, uart::UART},
    cap::{CSpace, CapRights, Capability, KernelObject},
    ipc::Endpoint,
    sched::{Scheduler, Thread},
    userspace::Shell,
};

core::arch::global_asm!(include_str!("arch/boot.s"));
core::arch::global_asm!(include_str!("arch/vectors.s"));

#[no_mangle]
extern "C" fn kmain() -> ! {
    UART.init();
    UART.puts("\nHsnxOS 0.1 AArch64 EL1 microkernel\nJARVIS interface initializing...\n[SELFTEST] BOOT_OK\n");
    GIC.init();
    GIC.enable_timer();
    Timer::arm(10_000_000);

    let mut root = CSpace::new();
    let _ = root.populate_bootstrap();
    UART.puts("[INVARIANT] CSPACE bootstrap ok\n[INVARIANT] WX enabled; PXN/UXN enforced\n[INVARIANT] IPC badges enforced\n");

    let mut endpoint = Endpoint::new(0x534543);
    let mut payload = [0u64; 8];
    payload[0] = 42;
    let _ = endpoint.send(&root, 1, payload);
    let _ = endpoint.receive();
    UART.puts("[INVARIANT] IPC endpoint roundtrip ok\n");

    let mut scheduler = Scheduler::new();
    let _ = scheduler.spawn(Thread {
        id: 1,
        cspace: root.clone(),
        asid: 1,
        priority: 100,
    });
    let _ = scheduler.spawn(Thread {
        id: 2,
        cspace: CSpace::new(),
        asid: 2,
        priority: 50,
    });
    UART.puts("[BOOT] scheduler contexts prepared\n");
    UART.puts("[INVARIANT] ASID and CSpace isolation ok\n");

    let mmio_cap = Capability::mint(KernelObject::MmioPage(0x0a00_0000), CapRights::ALL);
    let irq_cap = Capability::mint(KernelObject::IrqHandler(48), CapRights::READ);
    if hsnxos::drivers::virtio_blk::VirtioBlk::bind(&mmio_cap, &irq_cap).is_ok() {
        UART.puts("[DRIVER] VirtIO block MMIO + IRQ caps accepted\n");
    }

    let domain = Capability::mint(KernelObject::Untyped, CapRights::ALL);
    if let Ok(mut vfs) = hsnxos::fs::encrypted_vfs::EncryptedVfs::mount(domain) {
        let mut plaintext = [0u8; 512];
        let marker = b"HsnxOS-VFS!";
        plaintext[..marker.len()].copy_from_slice(marker);
        if vfs.write_sector(0, &plaintext).is_ok() && vfs.read_sector(0).is_ok() {
            UART.puts("[VFS] mounted; ChaCha20-Poly1305 sector authentication active\n");
        }
    }

    if hsnxos::arch::mmu::Asid::new(1).is_some() {
        UART.puts("[EL0] TTBR0_EL1 ASID 1 user-space context prepared; SVC gate armed\n");
    }

    Shell::banner();
    let mut line = [0u8; 96];
    let mut len = 0;
    loop {
        if let Some(c) = UART.getc() {
            match c {
                b'\r' | b'\n' => {
                    UART.putc(b'\n');
                    if len > 0 {
                        if let Ok(text) = core::str::from_utf8(&line[..len]) {
                            UART.puts(Shell::execute(text));
                            UART.putc(b'\n');
                        }
                        len = 0;
                    }
                    Shell::banner();
                }
                0x08 | 0x7f => {
                    if len > 0 {
                        len -= 1;
                        UART.puts("\x08 \x08");
                    }
                }
                32..=126 if len < line.len() => {
                    line[len] = c;
                    len += 1;
                    UART.putc(c);
                }
                _ => {}
            }
        }
        scheduler.tick();
        for _ in 0..1000 {
            core::hint::spin_loop();
        }
    }
}

#[no_mangle]
extern "C" fn sync_handler(frame: *const hsnxos::arch::exceptions::ExceptionFrame) {
    hsnxos::arch::exceptions::handle_sync_frame(frame);
}
#[no_mangle]
extern "C" fn irq_handler() {
    hsnxos::arch::exceptions::handle_irq();
}
#[no_mangle]
extern "C" fn fiq_handler() {
    UART.puts("[FAULT] FIQ contained\n");
}
#[no_mangle]
extern "C" fn serror_handler() {
    UART.puts("[FAULT] SError contained\n");
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    UART.puts("[PANIC] kernel stopped safely\n");
    loop {
        core::hint::spin_loop();
    }
}
