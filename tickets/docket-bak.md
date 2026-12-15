---
id: docket-bak
title: "Evaluate building docket's window on the component library Herdr uses (gpui-kit)"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Evaluated: Herdr composes its own widgets on a vendored base layer; the published kit works on Linux but fails the licence and dependency check and adds 147 packages. Owner decided: build like Herdr with own widgets, no new dependency (docket-q-deb0241960eb626a). Findings in builds/docket-bak/."
---

## Why
Owner, 2026-12-14: wants docket to match Herdr's look, feel and iconography, and asked whether Herdr's GPUI widgets can be used directly.

## Found so far (coordinator, 2026-12-14; verify before relying on it)
- Herdr's mods are written against `gpui-kit` / `gpui-base` (see ~/.config/herdr-app/gpui-kit.d.ts, "for gpui-shell 0.7.1").
- crates.io has `gpui-base` 1.0.0 and `gpui-component` 1.0.0 ("60+ desktop UI components"), Apache-2.0, repository github.com/longbridge/gpui-kit. Both depend on `gpui = "=0.3.0"`, the same GPUI docket uses, plus `gpui-fast` and `gpui-pre-macros`.
- Not checked: whether Herdr uses the published crates or a fork (it reports 0.7.1, crates.io is 1.0.0); whether Herdr's own widgets beyond the kit are published; what `gpui-fast` is; build size and compile time; cargo deny (licences, duplicate versions); whether the offscreen test harness still works; macOS.

## What
A research and spike ticket, no window change merged:
1. Answer the unchecked points from primary sources.
2. Spike: one docket screen (suggest the pull request card and a context menu) built with the kit's button, badge, menu, tabs and icons, rendered offscreen beside the current one.
3. Recommend: adopt the kit, copy specific widgets (Apache-2.0 permits with notice), or keep own widgets styled to match. New dependencies need the owner's say (Cargo files are protected; licence policy in deny.toml).

## Acceptance
- [ ] Written findings with sources, the spike renders, and a recommendation the owner can answer as one question

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
