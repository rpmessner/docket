---
id: docket-p9m.19.9
title: "Main fails the gate: the collision model names the forge host outside the forge module"
type: bug
status: closed
priority: 0
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-21
close_reason: "Merged as pull request 506 (a5152365): the forge host check and the text guard pass on main again; the exhaustive collision searches run only through the verify-collisions skill."
stage: "end"
---

## For you
The full gate passes on `main` again, so pull requests can publish.

## Why now
Since pull request 505 merged (2026-12-21, main 29730edb), `cargo test` fails on `main`: `crates/docket-core/tests/forge_boundary.rs` `host_protocol_stays_in_forge` reports `crates/docket-core/src/slots/reading/collision_model.rs:341`, which builds a pull request address with a literal `https://github.com/.../pull/...`. Only the forge module may know the host. Every publish merges `main` and runs this test, so every publish now fails (seen on docket-1ph.4, gate-fail-3.log). 505 was gated against an older `main`.

## Touches
`crates/docket-core/src/slots/reading/collision_model.rs` builds that address through the forge module (`crates/docket-core/src/forge.rs`: a `#[cfg(test)]` helper next to `Repo::pull`, or an existing public way to get a `Repo` for a slug). No product behaviour changes.

## Leaves alone
The boundary test itself and its list of allowed files; the collision model's search and its pinned state counts.

## How to check
`cargo test -p docket-core --test forge_boundary` passes on the branch and failed on 29730edb; `verify-collisions` still passes with the same state counts; full gate passes.

## Risk or cost
Small; test code only.

## Visual change
No

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg: scope widened. Main at 29730edb also fails the text guard on seven #[ignore] attributes in collision_model.rs; the build gives the exhaustive cases an environment-variable opt-in that verify-collisions sets, without changing the guard or the search bounds.
