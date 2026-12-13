# docket-dnc.30.1 — Go marks

Branch `feat/docket-dnc.30.1-go-mark`, base `471920442e820dd468407836753e06791882970c`. Clean checkout. No push, PR, merge, install or real ticket edits.

**Rollout:** upgrade the CLI, window and any hook readers before the first real mark. On the same scratch ticket the installed `docket check` failed with `go: unknown field`; the branch binary passed. Clearing restored a clean scratch Git tree.

## Contract

Optional ticket front matter, after kind if present and before stage:

```yaml
go: {"by":"ryan","at":"2026-12-13T18:23:07.131295281Z"}
```

Exactly two fields: `by` must be `ryan`, `at` a timestamp parsed by Jiff ending in Z. No null, extra fields or marks on closed tickets. Close clears the direct mark; repeated set preserves the timestamp and file hash. `ls --json` and `show` expose direct marks only. No copies on children. `ready --go [--json]` filters core readiness, then sorts by priority and natural ID, not creation date. An epic covers all descendants including future children. No child opt-out; clearing its own mark cannot negate an epic. Non-epic marks do not propagate.

`go ID [--clear] --ryan` requires an assertion, not authentication. Without the flag both edits fail. No process identity check: an agent that lies, edits Markdown directly or drives the window can change approval. Help and skill prohibit this. The window acts as Ryan; `ui send go ID` / `ungo ID` require that ticket's drawer open and are for agent tests on scratch repos only. Navigation logs Go/Ungo and refusals. A changed ticket is refused rather than approving a different revision. Board and Timeline markers show effective approval even when not ready. Inheritance is named in the drawer.

## Evidence and review

- Red first: missing core `ready_go`, absent CLI refusal messaging, GPUI click left the queue at zero. Green: `scripts/gate.sh` exit 0, 158 Rust tests, 9 Python tests. `docket check`, branch binary check and `git diff --check` passed. `repository_tickets_round_trip` compared parse/print bytes for all 35 repo tickets. Tests cover strict check, nested inheritance, blocked/claimed exclusions, tie ordering, close/reopen, GPUI pointer edits and stale refusal.
- Scratch window on silent workspace 15: `ui send select demo-wqk`, `ui send go demo-wqk` put only that ticket in the JSON queue. Wrong target refused; Timeline drawer ungo returned queue to `[]`. Verified both transitions and refusal in `ui events`. Closed PID 2663630; checked remaining docket clients against scratch runtime, none ours.
- Captures: [Mark go](evidence/before.png), [Go · clear and marked card](evidence/after.png), [Timeline](evidence/timeline.png).
- Standards review against base: core locked write path, explicit navigation and close effects, Theme colors only, no protected edits, dependencies or suppressions. Spec: no outstanding implementation gaps found; drawer edits, cards display. Ryan's own acceptance remains pending. Risk: older strict readers fail as proven above; unmarked corpus unchanged. Epic approval follows future hierarchy changes, not a frozen scope. When combining the sibling branch reconcile navigation event/effect lists, refusals for new states and exhaustive matches; rerun the gate.

Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (156 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.224s

OK
```

## Try it

From `~/dev/utils/docket-go`, use the prepared scratch repo and freshly built debug binary. Run the first block in a terminal, then the second in another.

```sh
S=$PWD/target/go-scratch
env XDG_CONFIG_HOME=$S/config XDG_STATE_HOME=$S/state XDG_RUNTIME_DIR=$S/run WAYLAND_DISPLAY=$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY target/debug/docket ui
```

Open “Show ticket age in the search results” and click **Mark go**. Check the card and Timeline for **Go**. Run:

```sh
D=$PWD/target/debug/docket
cd target/go-scratch/example
"$D" ready --go --json
```

Expect only `demo-wqk`. Click **Go · clear** and rerun the last command: expect `[]`. Does this distinguish permission from readiness clearly enough?

## Commits

- `110d4b944a767ac32c5d3458128bf66035b4436a` core mark, queue and close
- `d4fa45439bdf206b73859f29497d80c343d568bb` CLI and skill
- `e7564a9e576ddf3fd11f31004a42b57dee332329` checked fixtures and parse errors
- `e1ca71e13677283875ad99cc980018dd5d3454c1` window, wire, stale guard and GPUI test
- `a071f6c81896c42855ab28b51eb5b3eda5a964d4` spec and design pack
