# Security Policy

## Threat model
HsnxOS treats every userspace thread as potentially hostile. Security boundaries are physical memory, EL1 exception containment, per-domain CSpaces, immutable capability tokens, ASIDs, IPC endpoint badges, and strict page protections. External devices are untrusted until mediated by a capability-gated server.

## Formal invariants
1. No component begins with ambient authority.
2. Capability derivation can only reduce rights and cannot forge object identity.
3. Revocation cascades invalidate every derivation in a lineage.
4. Writable mappings are never executable and executable mappings are never writable; PXN/UXN are enforced.
5. Address translations are isolated by ASID and CSpace.
6. IPC delivery requires an endpoint capability and authenticates the sender by badge.
7. Scheduling never crosses CSpace or ASID boundaries.

## Reporting
Report vulnerabilities privately to the repository maintainers. Include AArch64 hardware/QEMU version, exploit preconditions, affected component, and a minimal reproducer. Acknowledgement target: 3 business days. Fix target: 30 days for critical issues and 90 days for non-critical issues. Coordinated disclosure is preferred.
