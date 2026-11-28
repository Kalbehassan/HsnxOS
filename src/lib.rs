#![cfg_attr(not(feature = "std-test"), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod arch;
pub mod cap;
pub mod drivers;
pub mod fs;
pub mod ipc;
pub mod mm;
pub mod sched;
pub mod userspace;
pub mod verification;

pub const SECURITY_INVARIANTS: [&str; 7] = [
    "zero-ambient-authority",
    "capability-unforgeability",
    "cascading-revoke",
    "strict-WX",
    "translation-isolation",
    "ipc-badge-authentication",
    "scheduler-CSpace-ASID-isolation",
];
