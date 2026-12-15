# docket-bgn — capacity pickup

Branch `fix/docket-bgn-capacity-next`, clean. Base `00fe64332411b25a14cc8be2b09d9576e4f44f6e`.

- `06b41bdafa115b7cc056f2675ac445665f0bcdea` supplied ticket
- `9d1d60ec5d205c655d9fef439c8a6db64a9cece9` fix, command tests, decision 33a and README

## Cause and rule

`capacity` took the first ready approvals without reading pickup evidence. It now shares the `ready --go` facts and core classifier. `next` is the ordered unclaimed IDs up to remaining slots. Liveness is applied at pickup rather than filtering out live tickets before counting. `excluded` counts otherwise ready approvals once per ticket, not per terminal, even at zero free slots. With no Herdr snapshot, `next` stays empty and `excluded` is null.

## Reproduction

Same isolated scratch Git repo, separate config/runtime directories and recording hc returning an empty live list. `ready --go --json` reported `pickup: held` for app-52t both times. `capacity --json` before:

```json
{"limit":null,"running":0,"repo_limit":null,"repo_running":0,"remaining":null,"ids":[],"status":"no limit configured","next":["app-52t"]}
```

After:

```json
{"limit":null,"running":0,"repo_limit":null,"repo_running":0,"remaining":null,"ids":[],"status":"no limit configured","next":[],"excluded":{"held":1,"waiting_on_you":0,"building":0}}
```

## Standards

Ready, no findings. Reviewed against base, AGENTS.md and house standards. No extra state, lint exceptions or protected changes. `git diff --check` clean. Both commit hooks passed. `docket check` valid; pre-existing stale Go warning on closed docket-b1n, untouched.

## Spec

Ready, no findings. Red: one free slot selected held test-1 instead of test-5; missing excluded field. Green: `python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket" -k capacity` ran 3 tests, OK. Covers held, owner hold, open step, held in-progress, unclaimed order, zero slots, duplicate live labels, unavailable Herdr and foreign blocker before/after closure. `crates/docket-window/src/builds.rs` uses the unchanged shared limits calculation and shows no next IDs. Both builds tests passed; no scratch window opened or left running.

## Risk

Ready, no findings. Level 5 CLI evidence above: held work cannot fill the free slot in the repro. Existing `next` remains an ID array and existing keys are intact. Pickup read errors propagate rather than authorizing work. The external launcher itself was not run; as with `ready --go`, GitHub pulls are not checked. Cheapest recheck: the focused Python command above.

Standards 0 / Spec 0 / Risk 0. No publication or ticket closure performed.

## Gate

`scripts/gate.sh` exit 0 (recording hc first on PATH). Tail excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
...
text guard ok (382 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.282s

OK
```
