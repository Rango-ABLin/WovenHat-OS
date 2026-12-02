# Independent review checklist (G0)

## Reviewer independence
- Reviewer must not be an author of any code under review.
- Reviewer must have no financial or employment relationship with the project
  maintainers beyond the review engagement.

## Review scope
- [ ] Architecture and codebase guide matches implementation.
- [ ] All stage acceptance gates pass on 1/2/4 CPUs with preserved logs.
- [ ] Clippy (host + kernel, all affected features) passes with -D warnings.
- [ ] Host test suite passes; no weakened assertions or increased timeouts.
- [ ] Audit artifacts retained; no deletion of historical evidence.
- [ ] Unsafe code documented and minimized; no assembly without architectural need.
- [ ] Userspace pointers validated and pinned before async use.
- [ ] Owner teardown, cancellation, generation reuse, bounded capacity, lock
      order, local preemption and cross-CPU races reviewed for every kernel
      object.
- [ ] Event-driven blocking only; no sleep/switch under IRQ lock.
- [ ] Physical presentation timing reported honestly (unmeasured under QEMU).
- [ ] Signing custody procedure followed; no private key on build host.
- [ ] Power-loss recovery verified (WovenFS durable recovery gate).

## Evidence
- Commit SHAs, audit artifact paths and serial logs attached to review report.
- Reviewer signs off with date and scope.
