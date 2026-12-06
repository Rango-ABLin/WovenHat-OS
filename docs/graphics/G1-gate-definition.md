# G1 gate definition (proposed, BLOCKED)

Date: 2026-12-06
Status: **PROPOSED / BLOCKED - NOT ACCEPTED, NOT IMPLEMENTED**

## Why blocked

- `docs/stage-status.md` (G0 rerun at `ec20ebd1`, 2026-12-06): "This run does not
  qualify G0 or G1 entry."
- Open G0 blockers: WHPX desktop qualification rows failed (sign-in reference
  mismatch; 4-CPU interaction timeouts), physical same-port mouse recovery not
  verified, native GPU/panel timing not verified, external sign-off open.
- Repo governance (`AGENTS.md`, `docs/master-development-roadmap.md`) requires
  ordered stage/gate progression and no false acceptance claims.

## Authorized starting point (when unblocked by owner)

Only after an explicit owner decision recorded in `docs/agent-coordination.md`
and `docs/stage-status.md` that either (a) G0 entry blockers are resolved with
retained evidence, or (b) G1 is accepted as a bounded docs/contracts-only track
independent of the failed desktop qualification rows (with rationale).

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
- Stage-status and coordination updated with honest BLOCKED/NOT ACCEPTED status.

## Evidence required to close G1-doc slice (when run)

- Commit/PR diff containing only authorized docs.
- Review note citing inspected source files and G0 evidence paths.
- Explicit statement of remaining G0/G1 blockers.
