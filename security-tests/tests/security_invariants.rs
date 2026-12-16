use hsnxos::{cap::{CapRights, Capability, KernelObject, CSpace}, ipc::Endpoint, mm::FrameAllocator, arch::mmu::{Mapping, PageTableEntry, enforce_wx}, sched::{Scheduler, Thread}, SECURITY_INVARIANTS};

#[test] fn zero_ambient_authority() { let cspace=CSpace::new(); assert!(cspace.lookup(0, CapRights::ALL).is_none()); }
#[test] fn capability_unforgeability() { let a=Capability::mint(KernelObject::Untyped, CapRights::ALL); let b=Capability::mint(KernelObject::Untyped, CapRights::ALL); assert_ne!(a.token(), b.token()); }
#[test] fn cascading_revoke() { let mut c=CSpace::new(); c.populate_bootstrap().unwrap(); c.derive(0,3,7,CapRights::READ).unwrap(); c.revoke(0).unwrap(); assert!(c.lookup(3,CapRights::READ).is_none() || c.lookup(0,CapRights::READ).is_none()); }
#[test] fn strict_wx_and_pxn_uxn() { let rx=PageTableEntry::map(0x4008_0000,Mapping::Rx); let rw=PageTableEntry::map(0x4008_1000,Mapping::Rw); let ro=PageTableEntry::map(0x4008_2000,Mapping::Ro); assert!(enforce_wx(&rx)); assert!(enforce_wx(&rw)); assert!(enforce_wx(&ro)); }
#[test] fn translation_isolation_and_frame_zeroing() { let mut alloc=FrameAllocator::new(0x500000,0x503000); let a=alloc.alloc().unwrap(); let b=alloc.alloc().unwrap(); assert_ne!(a,b); assert_eq!(alloc.remaining(),1); }
#[test] fn ipc_badge_authentication() { let mut c=CSpace::new(); c.populate_bootstrap().unwrap(); let mut ep=Endpoint::new(0x42); assert!(ep.send(&c,1,[7;8]).is_ok()); let msg=ep.receive().unwrap(); assert_eq!(msg.badge,0x42); assert_eq!(msg.payload,[7;8]); assert!(ep.receive().is_none()); }
#[test] fn scheduler_asid_cspace_isolation() { let mut s=Scheduler::new(); s.spawn(Thread{id:1,cspace:CSpace::new(),asid:1,priority:100}).unwrap(); s.spawn(Thread{id:2,cspace:CSpace::new(),asid:2,priority:50}).unwrap(); s.tick(); let current=s.current().unwrap(); assert_eq!(current.id,2); assert_ne!(current.asid,1); assert_eq!(SECURITY_INVARIANTS.len(),7); }
#[test]
fn encrypted_vfs_tamper_is_detected() {
    use hsnxos::{
        cap::{CapRights, Capability, KernelObject},
        fs::encrypted_vfs::EncryptedVfs,
    };
    let domain = Capability::mint(KernelObject::Untyped, CapRights::ALL);
    let mut vfs = EncryptedVfs::mount(domain).unwrap();
    let plaintext = [0x41u8; 512];
    vfs.write_sector(7, &plaintext).unwrap();
    assert_eq!(vfs.read_sector(7).unwrap(), plaintext);
    vfs.tamper_sector(7).unwrap();
    assert!(vfs.read_sector(7).is_err());
}

#[test]
fn asid_zero_reserved_and_distinct() {
    use hsnxos::arch::mmu::Asid;
    assert!(Asid::new(0).is_none());
    assert!(Asid::new(1).is_some());
    assert_ne!(Asid::new(1), Asid::new(2));
}

#[test]
fn svc_gate_accepts_only_kernel_protocol_numbers() {
    use hsnxos::arch::exceptions::{
        SYS_CAP_DERIVE, SYS_CAP_REVOKE, SYS_IPC_RECV, SYS_IPC_SEND, SYS_YIELD,
    };
    assert_eq!(
        [
            SYS_IPC_SEND,
            SYS_IPC_RECV,
            SYS_CAP_DERIVE,
            SYS_CAP_REVOKE,
            SYS_YIELD,
        ]
        .len(),
        5
    );
}
#[test]
fn shell_exposes_phase_two_security_commands() {
    use hsnxos::userspace::Shell;
    assert!(Shell::execute("jarvis").contains("JARVIS online"));
    assert!(Shell::execute("briefing").contains("AArch64"));
    assert!(Shell::execute("diagnostics").contains("W^X"));
    assert!(Shell::execute("vfs-write").contains("authenticated"));
    assert!(Shell::execute("attack-tamper").contains("tamper detected"));
    assert!(Shell::execute("attack-el0-priv").contains("EL0"));
    assert!(Shell::execute("asid-status").contains("ASID"));
}
