---
id: docket-el7
title: "GPUI actions trip the untyped-JSON lint ban: decide the exception for the Mac menu bar"
type: chore
status: open
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: null
close_reason: null
---

## For you
docket can use GPUI actions (which the Mac menu bar needs) without failing its own ban on untyped JSON: either one approved, narrowly scoped lint exception, or a route that needs none.

## How to check
The gate passes on the Mac menu bar build (docket-e8q) with the owner's chosen route; if an exception is chosen, the expectation baseline in the protected lint config is exactly 1 and the expectation sits on one hand-written action builder that rejects all JSON input.

## Visual change
No

## Details
Found 2026-12-21 by the docket-e8q build: `gpui::actions!` and any manual `Action` impl name `serde_json::Value` in `Action::build`; `clippy.toml` disallows that type and AGENTS.md sets the expectation baseline to zero, changed only with the owner's approval. This ticket exists to carry that decision; the work itself rides docket-e8q.

## Notes
- 2026-12-21 docket: Backlog: Created without an approved epic
- 2026-12-21 user: 2026-12-21 coordinator t5cg: decided, Allow one exception. The change rides docket-e8q; close this with it.
