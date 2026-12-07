# G1 gate definition

Date: 2026-12-06
Status on 2026-12-07: **Accepted for the bounded documentation scope.**

## Entry evidence

- `docs/stage-status.md` (G0 rerun at `ec20ebd1`, 2026-12-06): "This run does not
  qualify G0 or G1 entry."
- The desktop matrix subsequently passed, and the operator confirmed native
  same-port mouse recovery. On 2026-12-07 the owner closed G0 with the
  available evidence and deferred the remaining hardware and external
  qualification checks. See [current G0 status](../stage-status.md).
- Repo governance (`AGENTS.md`, `docs/master-development-roadmap.md`) requires
  ordered stage/gate progression and no false acceptance claims.

## Owner authorization

The owner directed G1 to proceed on 2026-12-07 after recording G0 closure.
The resulting [architecture and ABI inventory](G1-architecture-and-abi.md)
records the source review, retained evidence and G2 prerequisites.

## G1 scope (bounded)

G1 is a **graphics architecture/contracts/ABI documentation and compatibility
inventory** increment. It does NOT authorize native GPU acceleration, DMA/GPU VM
enablement, driver execution, or desktop behavior changes.

Required deliverables:
- G1 architecture/ownership/trust-boundary document mapping actual kernel and
  userspace components (`display`, `compositor`, `user_graphics`, `graphics_abi`,
  `virtio_gpu`, syscall dispatch, libwoven wrappers, shell).
- G1 ABI inventory: existing graphics syscalls (98-121,200-202,207), argument
  contracts, handle/ownership rules, error behavior, and compatibility
  constraints; relationship to `ABI_NEGOTIATE` (243) / `libwoven::abi`.
- G1 security/resource-limit inventory: quotas, generation checks, lease rules,
  invalid-handle paths, cleanup-on-exit, known gaps.
- G1 G0-verification record (link to discovery report + retained evidence paths).
- G1 limitation/risk register and explicit G2-prerequisite list (no G2 readiness
  claim unless prerequisites satisfied).

## Non-goals / forbidden claims

- No new hardware support claims.
- No "GPU acceleration" / "Vulkan/OpenGL/WDDM compatible" claims.
- No physical qualification claims from QEMU.
- No bypass of capability checks, lease checks, or resource quotas.

## Acceptance gate (for this bounded G1-doc slice)

- Docs are factually consistent with source and retained evidence.
- No source code/ABI/behavior changes.
- `git diff --check` clean for changed docs.
- Stage status and coordination record the bounded acceptance and carry forward
  the deferred qualification work.

## Evidence required to close G1-doc slice (when run)

- Commit/PR diff containing only authorized docs.
- Review note citing inspected source files and G0 evidence paths.
- Explicit statement of remaining G0/G1 blockers.
