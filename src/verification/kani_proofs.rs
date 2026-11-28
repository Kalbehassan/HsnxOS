#[cfg(kani)]
mod proofs {
    use crate::arch::mmu::{enforce_wx, Mapping, PageTableEntry};
    use crate::cap::{CSpace, CapRights, Capability, KernelObject};

    #[kani::proof]
    fn capability_derivation_cannot_escalate() {
        let source_rights = CapRights {
            read: kani::any(),
            write: kani::any(),
            grant: kani::any(),
        };
        let source = Capability::mint(KernelObject::Untyped, source_rights);
        let derived_rights = CapRights {
            read: kani::any(),
            write: kani::any(),
            grant: kani::any(),
        };
        if let Some(derived) = source.derive(kani::any(), derived_rights) {
            assert!(!derived_rights.read || source_rights.read);
            assert!(!derived_rights.write || source_rights.write);
            assert!(!derived_rights.grant || source_rights.grant);
        }
    }

    #[kani::proof]
    fn cascading_revocation_is_total_for_lineage() {
        let mut cspace = CSpace::new();
        assert!(cspace.populate_bootstrap().is_ok());
        assert!(cspace.derive(0, 3, kani::any(), CapRights::ALL).is_ok());
        assert!(cspace.derive(3, 4, kani::any(), CapRights::READ).is_ok());
        assert!(cspace.revoke(0).is_ok());
        assert!(cspace.lookup(3, CapRights::READ).is_none());
        assert!(cspace.lookup(4, CapRights::READ).is_none());
    }

    #[kani::proof]
    fn wx_is_bit_precise() {
        let mapping = if kani::any() {
            Mapping::Rx
        } else {
            Mapping::Rw
        };
        let entry = PageTableEntry::map(kani::any(), mapping);
        assert!(enforce_wx(&entry));
    }
}
