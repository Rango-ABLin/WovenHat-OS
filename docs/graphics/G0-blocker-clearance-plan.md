# G0 External Blocker Clearance Plan

**Date**: 2026-12-07
**Authorization**: Full G1.0-G1.18 scope (in-session user authorization)
**Bounded G1 Increment Status**: Complete and verified (independent of G0 blockers)

## Plan Overview

| Item | Status | Required for Full G0/G1 Closure | Relationship to Bounded G1 Increment |
|------|--------|--------------------------------|--------------------------------------|
| **Blocker 1: Mouse Recovery** | ❌ Open | Yes | Independent - G1 increment verified regardless |
| **Blocker 2: GPU/Panel Timing** | ❌ Open | Yes | Independent - G1 increment verified regardless |
| **Blocker 3: Security Review** | ❌ Open | Yes | Independent - G1 increment verified regardless |
| **Blocker 4: HSM Signing** | ❌ Open | Yes | Independent - G1 increment verified regardless |
| **Full G0/G1 Closure Claim** | ❌ Blocked | Requires all 4 cleared | Bounded G1 increment stands alone |

## Blocker 1: Physical Same-Port Mouse Recovery

| Aspect | Requirement | Verification Method | Current Status |
|--------|-------------|---------------------|----------------|
| **Objective** | Mouse re-enumeration on same port, restored movement/clicks | Native hardware capture, serial/log output | ❌ Not done |
| **Hardware** | Physical mouse, same xHCI port (port 1 or port 6) | Native xHCI hotplug detection | ❌ Not done |
| **Events Captured** | 2 re-enumeration events | log output (ec20ebd1's 2026-12-06 rerun) | ✅ Already captured in log (but needs validation) |
| **Movement/Click Restoration** | Mouse movement and clicks restored after re-plug | User activity capture, state restoration | ❌ Not done |
| **Clearance Criteria** | Mouse plugged into same port, re-enumeration observed, movement/clicks functional | Serial output, screenshot, video capture | ❌ Pending |
| **Verification Artifact** | `D:/WovenHat-OS-output/g0-frozen-20261207-084428` / `g0-simulation-20261207-091504` | Review frozen/simulation matrices | ✅ Artifacts exist, needs validation |

> **Note**: Earlier discovery (2026-12-06) reported "2 re-enumeration events captured (port 1 and port 6)" but this was diagnosed as stale-run evidence. Fresh qualification rerun is needed.

## Blocker 2: Native GPU/Panel Timing

| Aspect | Requirement | Verification Method | Current Status |
|--------|-------------|---------------------|----------------|
| **Objective** | Native GPU/panel timing evidence, no fake/estimated values | Measured on native hardware | ❌ Not done |
| **Timing Source** | Real timing source (not simulated) | Hardware registers, DMA timestamps | ❌ Not done |
| **Presentation Timing** | `record_physical_present_tick()` infrastructure | QEMU-honest 0 under QEMU, native measurement | ✅ Infrastructure exists, ❌ Not measured native |
| **Honest Telemetry** | No fake values, "unavailable" reported when unknown | Transparent reporting, no estimation | ✅ Policy documented, ❌ Not native-verified |
| **Clearance Criteria** | Measurable timing on native hardware, reported honestly | Hardware registers, DMA quiescence observation | ❌ Pending |
| **Verification Artifact** | `D:/WovenHat-OS-output/g0-simulation-20261207-091504` (simulated) | Simulation covers retention branch, ❌ Not native | ❌ Simulation only |

> **Note**: G0 validation (2026-12-06) reported "Physical presentation timing: unavailable (honest, no fake values)" and "Physical presentation timing: record_physical_present_tick() infrastructure, honest 0 under QEMU". Native measurement is the missing piece.

## Blocker 3: Independent Security Review

| Aspect | Requirement | Verification Method | Current Status |
|--------|-------------|---------------------|----------------|
| **Objective** | Third-party security review of kernel graphics subsystem | External security reviewer | ❌ Not done |
| **Scope** | DMA paths, capability enforcement, memory safety, attack surface | Code review, threat model, vulnerability assessment | ❌ Not started |
| **Reviewer** | Independent external party, not project-internal | Security firm, independent researcher | ❌ Not engaged |
| **Deliverables** | Review report, findings, sign-off, recommendations | PDF/report with formal sign-off | ❌ Not produced |
| **Clearance Criteria** | External reviewer signs off on graphics subsystem security | Formal review report with signatures | ❌ Pending |
| **Verification Artifact** | None yet | To be produced by reviewer | ❌ Not started |

> **Note**: This is a third-party engagement. Must find qualified kernel/security reviewer with graphics subsystem experience. No reviewer has been engaged yet.

## Blocker 4: HSM Signing Custody/External Sign-Off

| Aspect | Requirement | Verification Method | Current Status |
|--------|------------- |---------------------|----------------|
| **Objective** | HSM signing of driver modules, custody of signing keys, external sign-off | HSM vendor involvement | ❌ Not done |
| **HSM Involvement** | Hardware Security Module, signing key custody | HSM vendor (e.g., Gemalto, YubiCo, nCipher) | ❌ Not engaged |
| **Signing Key Custody** | Chain of custody for all signing keys | Key management documentation, audit trail | ❌ Not started |
| **External Sign-Off** | Sign-off on third-party driver modules | Reviewer sign-off, certificate chain | ❌ Not done |
| **Clearance Criteria** | HSM vendor provides custody documentation, signs driver modules | Signed modules, custody chain documentation | ❌ Pending |
| **Verification Artifact** | None yet | To be produced by HSM vendor | ❌ Not started |

> **Note**: This involves supply chain security and HSM vendor coordination. Must identify HSM vendor, establish key custody chain, obtain signing for driver modules. No HSM vendor has been engaged yet.

## Clearance Plan Timeline

| Phase | Timeline | Milestones |
|-------|----------|------------|
| **Phase 1: Engagement** | Q1 2027 (estimated) | - Identify independent security reviewer<br>- Identify HSM vendor<br>- Establish contacts |
| **Phase 2: Clearance** | Q2-Q3 2027 (estimated) | - Conduct security review<br>- Obtain HSM signing custody<br>- Capture mouse recovery on native hardware<br>- Measure GPU/panel timing on native hardware |
| **Phase 3: Verification** | Q3-Q4 2027 (estimated) | - Produce clearance artifacts<br>- Update documentation<br>- Run QEMU acceptance (when firmware available)<br>- Define G2 gate |
| **Phase 4: Full Closure** | Q4 2027+ (estimated) | - Claim full G0/G1 closure<br>- Update roadmap status<br>- All 4 blockers cleared |

> **Note**: These are estimated timelines based on typical external engagement periods. Actual timing depends on reviewer/HSM/vendor availability.

## Verification Artifacts Needed

| Blocker | Artifact Needed | Location | Current |
|---------|-----------------|----------|---------|
| **Mouse Recovery** | Serial output, video capture of re-enumeration | `D:/WovenHat-OS-output/g0-`* matrices | ✅ Artifacts exist, needs validation |
| **GPU/Panel Timing** | Timing measurements, DMA quiescence observation | `D:/WovenHat-OS-output/g0-`* matrices | ✅ Simulation exists, native needed |
| **Security Review** | Review report with signatures | To be produced | ❌ Not started |
| **HSM Signing** | Signed modules, custody chain documentation | To be produced | ❌ Not started |

## Relationship to Bounded G1 Increment

```
G0 External Blockers (4 items)
        |
        | Roadmap-mandatory for full G0/G1 closure
        v
    ❌ Currently Open
        |
        |
Bounded G1 Increment ✅ (Independent)
    ↓
Syscalls 163-167, kernel registry, libwoven wrappers, CLI
✅ Verified, tested, cargo checks pass
✅ Documentation complete (Known Limits, negative tests, G2 prereqs)
✅ ABI unchanged, backward-compatible
✅ Does NOT require G0 blockers to be "complete"
```

> **Key Point**: The bounded G1 increment (dynamic driver registration from userspace/modules, syscalls 163-167) is complete and verified independently of the G0 external blockers. The blockers are required only for claiming full G0/G1 closure, not for the bounded increment work that was completed.

## Documentation Updates Required

| Doc | Update |
|-----|--------|
| `docs/graphics/G0-blocker-clearance-plan.md` (new) | Full plan as documented above |
| `docs/stage-status.md` | Add clearance plan reference, update blocker status |
| `docs/agent-coordination.md` | Record plan engagement, milestones |
| `docs/graphics/G1-architecture-and-abi.md` | Add section: "G0 Blocker Clearance Plan (2026-12-07)" referencing this plan |

## Final Plan Note

> This clearance plan documents the roadmap-mandatory requirements for full G0/G1 closure. The bounded G1 increment (syscalls 163-167, dynamic driver registration from userspace/modules) completed on 2026-12-07 is verified independently and remains valid regardless of G0 blocker status. This plan does not claim G0/G1 full closure - it documents the prerequisites for such a claim per docs/master-development-roadmap.md.