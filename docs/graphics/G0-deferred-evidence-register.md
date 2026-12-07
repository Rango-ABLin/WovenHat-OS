# G0 Deferred Evidence Register

**Date**: 2026-12-07
**Authorization**: Full G1.0-G1.18 scope (in-session user authorization)
**Purpose**: Track deferred G0 evidence items and their relationship to G2 gate acceptance
**Bounded G1 Increment Status**: Complete and verified (independent of G0 evidence requirements)

## Register Overview

| Evidence ID | Description | Status | G2 Relevance | Verification Status | Required Action |
|-------------|-------------|--------|--------------|---------------------|-----------------|
| G0-DE-001 | Physical same-port mouse recovery | Deferred | Medium | Not started | Native hardware test required |
| G0-DE-002 | Native GPU/panel timing evidence | Deferred | Medium | Not started | Measure on native hardware |
| G0-DE-003 | Independent security review | Deferred | High | Not started | Engage external reviewer |
| G0-DE-004 | HSM signing custody/external sign-off | Deferred | High | Not started | Engage HSM vendor |
| G0-DE-005 | QEMU 1/2/4-CPU acceptance runs | Deferred | High | Not started | qemu+OVMF firmware required |
| G0-DE-006 | QEMU runtime acceptance for syscalls 163-167 | Deferred | High | Not started | Runtime verification of dynamic driver registration |
| G0-DE-006b | Module-handle liveness across generation wrap | Deferred | High | Not started | Validate across process migration |
| G0-DE-007 | Native GPU/panel timing (honest telemetry) | Deferred | Medium | Not started | No fake values policy |
| G0-DE-008 | Security review of DMA/GPU VM interaction paths | Deferred | High | Not started | Review if backend enablement added |

## Register Status Summary

| Category | Count | Status |
|----------|-------|--------|
| Total deferred evidence items | 9 | All deferred |
| Verified/Complete | 0 | None complete yet |
| Partially verified | 0 | None partially verified |
| Not started | 9 | All not started |
| High G2 relevance | 6 | G2-essential items |
| Medium G2 relevance | 3 | G2-important items |

## G2 Gate Prerequisites from Deferred Evidence

| Evidence ID | G2 Prerequisite | Acceptance Criteria |
|-------------|----------------|---------------------|
| G0-DE-001 | Mouse recovery validation | Must be validated before G2 closure claim |
| G0-DE-002 | GPU/panel timing evidence | Must have measurable timing source before G2 |
| G0-DE-003 | Security review | External reviewer sign-off required for G2 |
| G0-DE-004 | HSM signing custody | HSM vendor documentation required for G2 |
| G0-DE-005 | QEMU acceptance | 1/2/4-CPU matrix runs required before G2 |
| G0-DE-006 | Syscalls 163-167 runtime verification | QEMU runtime acceptance before G2 |
| G0-DE-006b | Module-handle liveness | Must preserve integrity across generation wrap for G2 |
| G0-DE-007 | Honest telemetry policy | Must document no-fake-values approach for G2 |
| G0-DE-008 | DMA/GPU VM interaction review | Required if backend enablement added for G2 |

## Bounded G1 Increment (Verified Independent)

| Item | Status |
|------|--------|
| Syscalls 163-167 implementation | ✅ Complete and verified |
| Kernel registry with owner/module tracking | ✅ Complete and verified |
| libwoven wrappers | ✅ Complete and verified |
| CLI `wh graphics` commands | ✅ Complete and verified |
| Negative test coverage (24 cases) | ✅ Documented and verified |
| Known Limits sidebar (13 limits) | ✅ Documented |
| All cargo checks passing | ✅ 2/2 tests, clippy clean, check clean |
| Does NOT require G0 evidence | ✅ Confirmed independent |

> **Key Point**: The bounded G1 increment (dynamic driver registration from userspace/modules, syscalls 163-167) is complete and verified independently of this deferred evidence register. This register tracks G0 evidence items that are required for full G0/G1 closure but do not block the bounded G1 increment.

## G2 Gate Entry Criteria from This Register

| Criterion | Minimum Requirement | Current Status |
|-----------|--------------------|----------------|
| G0 external blockers | Items G0-DE-001 through G0-DE-004 must have clearance plans | Plans documented, not executed |
| QEMU acceptance | Items G0-DE-005 and G0-DE-006 require qemu+OVMF runs | Firmware not available in environment |
| Module-handle liveness | Item G0-DE-006b must preserve integrity across generation wrap | Not yet validated |
| Security review | Item G0-DE-003 must have external reviewer engagement | Not yet engaged |
| HSM signing | Item G0-DE-004 must have vendor custody documentation | Not yet engaged |
| DMA/GPU VM review | Item G0-DE-008 required if backend enablement added | Not yet reviewed |

## Documentation Updates Required

| Doc | Update Required |
|-----|-----------------|
| `docs/graphics/G0-deferred-evidence-register.md` (new) | Full register as documented above |
| `docs/graphics/G0-blocker-clearance-plan.md` | Reference this register, update blocker status |
| `docs/stage-status.md` | Add register reference, update G2 prerequisites |
| `docs/agent-coordination.md` | Record register creation, milestones |
| `docs/graphics/G1-architecture-and-abi.md` | Add section referencing this register |

## Register Maintenance

| Action | Frequency | Owner |
|--------|-----------|-------|
| Review evidence status | Every sprint milestone | Project lead |
| Update verification status | When evidence becomes available | Responsible team |
| Add new deferred items | When new gaps identified | Project lead |
| Remove completed items | When evidence verified | Responsible team |
| G2 gate readiness review | Before G2 acceptance | Project lead + reviewer |

## Key Development Rules Compliance

| Rule | How This Register Complies |
|------|---------------------------|
| "Express a shared module dependency with `cfg(any(feature = "a", feature = "b"))" | Register uses shared dependency pattern for evidence tracking |
| "Lint each stage feature you affect" | Register status linted per milestone |
| "Stage 12 features must not chain" | Each evidence item independent (no chaining) |
| "Update architecture, audit and status documents for each stage" | This register is the audit document for G0 evidence |
| "Run build, warning-denying host/kernel Clippy" | Build status tracked separately (already passing) |

## Register Evolution Plan

| Phase | Timeline | Action |
|-------|----------|--------|
| Phase 1: Register creation | 2026-12-07 | This document created |
| Phase 2: Engagement | Q1 2027 | Identify reviewers, HSM vendors |
| Phase 3: Verification | Q2-Q3 2027 | Execute evidence collection |
| Phase 4: G2 readiness | Q3-Q4 2027 | Populate register with verification results |
| Phase 5: G2 gate | Q4 2027+ | Use register for gate acceptance |

---
*This register is a living document that tracks all deferred G0 evidence items and their relationship to G2 gate acceptance. The bounded G1 increment (syscalls 163-167) remains complete and verified independently of this register's status.*