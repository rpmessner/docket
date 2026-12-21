---
id: docket-m5x
title: "Drop docket's foreman fallbacks: old lock, registry and actor names"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-f2t","docket-to0","sk-k6c"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 431."
stage: "end"
---

## For you
docket stops reading or taking anything with foreman's name once foreman is retired everywhere.

## Why now
docket-to0 added fallbacks so docket keeps working beside foreman: it also takes .foreman-write-lock, reads ~/.config/foreman when docket's registry is missing, and reads FOREMAN_ACTOR. They should go when no repo uses foreman any more (skills sk-k6c retires it).

## Touches
docket's write lock (drop the second lock), legacy_registry_dir and its notice, the FOREMAN_ACTOR fallback.

## Leaves alone
docket's own registry, lock and DOCKET_ACTOR.

## How to check
With foreman's folder present but no docket registry, docket reports a missing registry instead of reading foreman's. A write takes only .docket-write-lock. FOREMAN_ACTOR is ignored.

## Risk or cost
Breaks any machine still relying on foreman's files; do it only after every machine has docket's registry.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-19 user: Before merge: confirm docket's own registry exists on this machine and on work_mac (ask the work_mac docket session for a read-only check), since this removes the fallback to foreman's registry.
- 2026-12-20 user: Coordinator 2026-12-20: work_mac has no docket registry (projects.toml missing; installed 55216cd4 predates it). Don't merge #431 until owner step docket-s-9b2c634bb0e5d1af (update docket on work_mac, then docket registry adopt) is done, even with Approve.
- 2026-12-20 user: Issue chat 2026-12-20: owner says he cannot do step docket-s-9b2c634bb0e5d1af as written. Its first action reads "the way you normally install it there", but in his words: "I dont normally install docket anywhere, the agents have been doing it, so I honestly have no idea how I would go about updating it manually". The step needs exact actions or another route. Facts checked here: `docket registry adopt` (#433) is on the work branch feat/docket-dnc.37.3-split-desk and not on origin/main, so work_mac must install from the work branch; README "Set up this checkout" gives `cargo install --path crates/docket-cli --locked`.
- 2026-12-20 user: Issue chat 2026-12-20: owner pasted work_mac output. Checkout moved to 84f97df (contains #433); `cargo install --path crates/docket-cli --locked` installed to ~/.asdf/installs/rust/1.100.1/bin/docket, not ~/.cargo/bin. Running that binary, `docket registry adopt` printed "Copied foreman.toml to projects.toml." (no project count). `which -a docket` shows only ~/.cargo/bin/docket, which is still the old build without `registry`. Owner told to reinstall with `--root ~/.cargo`; not yet confirmed. Step docket-s-9b2c634bb0e5d1af still for the owner to complete.
- 2026-12-20 user: Issue chat 2026-12-20: owner pasted work_mac output after `cargo install ... --root ~/.cargo`: ~/.cargo/bin/docket replaced with the 84f97df build, and plain `docket registry adopt` now prints "Skipped foreman.toml: projects.toml already exists." So the docket on PATH there has `registry` and docket own registry exists. Not yet confirmed: window relaunched and still listing projects. Step docket-s-9b2c634bb0e5d1af still open for the owner.
