# docket-vbd: a Backlog root with an open owner ask is a wait, not a stall

Branch `fix/docket-vbd-stalled-asks`, HEAD `14285ff8d06e3164323c2c74d23af211fefe77af`, base `b5ff03021482e96b665b3a695fdb2765091e33ba`. One commit, not pushed.

## Summary

`docket stalled` now accounts a Go ticket as `blocked_by` ("waiting for <ask id>") instead of `stalled` when its blocker root is in Backlog and an open owner step or question, read in the root's own repo, names the root or one of the root's ancestor epics (by the ask's ticket or its evidence).

- `docket-core`: `ForeignBlocker` carries `lineage` (the root's ancestors, nearest first). New `stalled::ForeignAsk`, `Evidence.foreign_asks`, and `stalled::foreign_asks(repo)`, which reads open steps and questions only in repos that hold a non-closed foreign blocker of approved work. `waiting()` checks them in the Backlog arm.
- `docket-cli`: `stalled` and the remote ledger pass `foreign_asks` into `Evidence`.
- No new accounted kind, so `docket contract --json` is unchanged. `docket hold` is untouched.
- `docket-window` (`go/pickup.rs`) passes `foreign_asks: &[]`, only to compile. The window's stalled list is unchanged (out of scope).

## Evidence

- `cargo test -p docket-core --test stalled`: 8 passed. New tests cover an ask whose ticket or evidence names the root or its epic (waits, reason carries the ask ID, `problem()` is None); no ask, an ask naming something else, and an ask in another repo (stay stalled).
- `cargo test -p docket-cli --test stalled_asks` (new, end to end through the binary with two repos, an hc fixture and `docket step create`): `stalled` before any ask, then `blocked_by` with the step ID after `step create --ticket <root's epic>` in the root's repo, then `stalled` again after `step done`. `--test stalled` (33 tests) still passes.
- Gate (`scripts/gate.sh` via closeout) passed at HEAD, exit 0: fmt, clippy, no-desktop, test (1231s), deny, lint-floor, guard-text, script-tests. Recorded in `builds/docket-vbd/gates.json`. Exact command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
- Not reproduced live: the brief's `~/dev/dotfiles` case has moved on. `sk-ax0` now has Go and its step is gone (`docket step list` in skills returns `[]`), so dot-uef.6 to .9 are already `blocked_by` ("waiting on skills · sk-ax0.N") with the installed docket and with this build's binary alike. This build's binary in dotfiles:

```
dot-uef.6 blocked_by sk-ax0.1  "waiting on skills · sk-ax0.1"
dot-uef.7 blocked_by sk-ax0.2  "waiting on skills · sk-ax0.2"
dot-uef.8 blocked_by sk-ax0.3  "waiting on skills · sk-ax0.3"
dot-uef.9 blocked_by sk-ax0.4  "waiting on skills · sk-ax0.4"
```

  So the dotfiles "after" quote is not evidence of the fix. The sandbox CLI test above is the evidence.

## Merge Danger

Low. Read-only accounting change. `foreign_asks` adds reads of question and step records in foreign repos that hold a non-closed blocker; unreadable repos add nothing and stay stalled. No wire format, config or persisted data change (`lineage` is `serde(skip)`).

## Review notes

- Standards: fmt and clippy clean (untyped JSON in the new test replaced by structs). No new abstraction beyond `ForeignAsk`.
- Spec: matches the decisions. Asks matched by ticket or evidence against the root or its ancestors, read in the root's repo, existing `blocked_by` kind reused.
- Risk: no persistence or concurrency change; one extra read pass per `stalled` call, limited to repos with open foreign blockers.
- Gap, not fixed: a local (same-repo) Backlog blocker with an open local ask still returns `stalled`, since the brief and repro are cross-repo. Worth a follow-up ticket if wanted.
- Gap, not fixed: the window's stalled list passes no foreign asks, so it can still show such a ticket as stalled while the CLI says waiting. The brief put the window out of scope.
- Unverified: the live dotfiles repro (see Evidence); the question path is covered by the core test only, not end to end in the CLI.
