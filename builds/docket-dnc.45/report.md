# docket-dnc.45 — Go or Backlog

Round 2 built and verified on `feat/docket-dnc.45-no-undecided`, HEAD `31ce3e34618ff36503643ac415f0dd0bb443f185`. No push, PR, install, ticket closure or real migration. Coordinator owns those steps. The coordinator removed the pre-existing untracked .37.26 before the merge; .45 is the only untracked file and is untouched.

**Close-out:** After the closed file reaches main, the coordinator runs `docket check --clean-closed ID` there, without an owner flag. No owner task. See `docs/coordinator.md` step 8.

- `c7864fb` core decision machine, write/undo paths, warnings, CLI migration and tests
- `6319e96` window actions and review labels, rendered tests and documentation
- `3d4d086` merged `origin/feat/docket-dnc.37.3-split-desk` at `dc7dd18` in round 1
- `a49003f` failure rollback, linked-store contracts and cascade tests
- `3e42994` help examples and Active-map fixture after batch undo
- `5d85668` merged All projects at `246bed9` (latest integration ref, verified ancestor)
- `01eac6c` grouped Board in-review labeling and rendered test
- `31ce3e3` targeted, agent-permitted cleanup after closure reaches main, docs and CLI tests

## Route table

Before = input state. After = current checkout on a successful edit. Backlog is still `status: deferred`; system parking notes say `YYYY-MM-DD docket: Backlog: <reason>`. No owner grants are inferred from notes.

| Route | Before | After |
| --- | --- | --- |
| `new` | absent | Backlog without an approved ancestor; otherwise open with `go_from` |
| `update --status open/in_progress` | parked or closed | Backlog if no approval, otherwise inherited Go; existing direct approval stays |
| `update --status deferred` | inherited or unmarked | Backlog with note; direct Go still requires owner triage |
| `reopen` | closed | Backlog unless it inherits Go |
| Bring back | Backlog | Inherited Go or still Backlog, with explanation |
| CLI Go, drawer Mark go, Backlog Mark go | Backlog | Open with direct Go |
| Keep Go | inherited | Direct Go, survives loss of epic approval |
| Remove go / CLI clear | direct | Inherit if possible, else Backlog |
| Clear, park or close epic | inherited descendants | Direct children retain own grants; others fall back to another marked epic or park |
| Change parent | inherited | Resolve new ancestry; park if none. Already parked stays parked |
| Backlog / Park (Timeline or Go) | direct, inherited or legacy unmarked | Backlog; direct mark revoked by owner |
| Still wanted | approved or parked | Same decision; note added. Legacy unmarked edits park |
| Undo Go, Graph/Go batch undo | direct | Restore Backlog or fall back to inheritance; park descendants losing approval |
| Other triage undo | parked/closed/edited | Restore only if valid; refuse a restoration without Go or over a later mark |
| Close / Close as stale | open | Main close clears the mark. Linked close retains the shared mark; main stays approved. The warning names `docket check --clean-closed ID`. |
| `check --clean-closed ID` | main file closed | Removes only that stale mark; success again if already absent. No ticket edits. Refuses from linked, with missing or non-closed main file, or combined with `--clean-go`. |
| `park-unmarked` | legacy unmarked, including epics | Backlog. Repeating returns `[]`; existing approvals and parked rows unchanged |

Evidence: core `tests/go.rs` (`open_routes_never_lose_the_decision` failed on `new` with `Open, Undecided` before implementation), `decision::tests::unmarked_is_only_an_input`, `cascade_keeps_fallbacks_and_refuses_an_unwritable_child_before_revoking`, batch and receipt tests; CLI `tests/write.rs` and `tests/commands.py`; rendered `input_tests::wake` triage, Go, graph batch, backlog round-trip and review cases. `linked_close_keeps_main_approved` creates a real temporary Git worktree, checks explicit clear separately, closes on the branch, checks stale warning and refusal of linked cleanup, then rechecks main's ready Go queue. It now also proves refusal while main is open, copies the scratch closed file into main, checks that linked cleanup still refuses, tests missing ID and mixed options, runs the agent command twice, verifies the mark is gone and the file unchanged, and asserts a clean `check`. The `commands.py` owner cleanup contract still passes.

## Standards

Reviewed from `adba5099008060403afbdafd38f49d23fab1415a`, separating sibling integration commits from this branch's diff. The decision state machine is in core (`repository/write/decision.rs`), with `TABLE` coverage and effects applied outside `step`. Fixed overlong write, batch and window test functions. No protected changes, new dependencies, lint overrides or wire fields. No open Important/Critical findings.

## Spec

Fixed legacy undo, batch undo and Bring back paths, including the incorrect window success text. `check` names both ends of closed→open blocker edges. Board and Graph say **in review** without changing dispatch or CLI eligibility. Rendered test failed before the label and passed afterward. Inspected made-up GPUI captures `/tmp/d45-shots/watch-review-graph.png` and `/tmp/d45-shots/watch-review-board.png`. `ready --unmarked` is retained with the existing parent-epic exclusion; `check` and repair cover all unmarked epics too. README, spec 31/33/36/39 and close-out instructions updated. Round 2 found the new All projects grouped Board bypassed the review labeling. Reproduced in `grouped_board_mixes_lanes_and_epic_tiles`, shared the scoped dashboard renderer and verified both grouped and individual views.

## Risk

Found and fixed an Important failure: a read-only mark directory could leave a parked cascade over a live mark. Reproduced the lost inherited approval, added guarded rollback, then verified read-only child and read-only store cases. Legacy inline grants are not replayed by undo. Current checkout writes use existing checkout/common locks. Multiple renames are not a crash-atomic transaction; interrupted writes may require the existing conflict or stale-mark cleanup. The new exception is strictly one closed ticket: core checks the main checkout and reads its local ticket snapshot under both locks, then uses the validated ticket ID to remove its mark. No grant, active revocation or missing-ticket cleanup authority added. Owner bulk cleanup still requires `--owner`.

**Residual, per coordinator instruction:** explicit owner Remove go or Park from a linked checkout still revokes the shared mark but never edits another checkout. This can leave open unmarked work in main. Main's `check` warns and names `docket park-unmarked`; verified in `linked_close_keeps_main_approved`. Closing on a linked branch is different: the mark survives. Once a closed file reaches main via Git, `check` warns stale until the coordinator runs `docket check --clean-closed ID` there. Closing directly in main clears it. Do not clean from the build checkout.

Remaining: coordinators review and migrate their own repos; no other repo was migrated. Main checkout `docket check` valid, no errors, two existing stale warnings (`docket-b1n`, `docket-dnc.42`). These are from the installed pre-change binary. The coordinator can clear each with the new command once installed. No real marks were touched by this build. No Herdr terminals or desktop windows started; existing docket PID was not a scratch process. No browser app, unit, preview URL, database, walkthrough or recording applies.

## Try it

Replay the linked-close handoff entirely in scratch repos with `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --locked --no-default-features --test write linked_close_keeps_main_approved` from this worktree. The single test should pass, including refusal and idempotency assertions.

In Bash, using the built binary and only disposable data (owner actions below are for this scratch repo only):

```bash
(
  set -eu
  d=/home/rpmessner/dev/utils/docket-nogap/target/debug/docket
  scratch=$(mktemp -d); cd "$scratch"
  export HOME="$scratch" XDG_CONFIG_HOME="$scratch" XDG_RUNTIME_DIR="$scratch" PATH=/usr/bin:/bin
  git init -q
  "$d" init --prefix demo
  epic=$("$d" new Project --type epic --json | jq -r .id)
  "$d" show "$epic"                 # Backlog
  "$d" go "$epic" --owner
  "$d" new Child --parent "$epic"   # Go via the epic
  "$d" go "$epic" --clear --owner
  "$d" show "$epic.1"              # Backlog; dated reason
  "$d" triage "$epic.1" bring-back --owner  # still deferred, no approved epic
  "$d" ready --unmarked --json      # [] (Herdr intentionally unavailable)
  # Simulate a legacy file in this temporary repo only.
  perl -pi -e 's/^status: deferred$/status: open/' "tickets/$epic.1.md"
  "$d" check                         # names the child and repair command
  "$d" park-unmarked                 # one ID
  "$d" ready --unmarked --json       # []
  "$d" check                         # valid, no migration warning
)
```

The scratch binary probe in `target/d45-scratch` returned `ticket sample-mwn has no Go; run docket park-unmarked`, then `["sample-mwn"]`, `[]`, `valid:true`. Its new child returned `go_from: sample-mwn` and cleared to `deferred` with `2026-12-14 docket: Backlog: Go removed from sample-mwn`. In the updated window, new unapproved work should appear in Backlog rather than the Go decision queue; an open blocker of Done work should say **in review** rather than Ready.

## Final gate

Round 2: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` ran once after merging `246bed9`, exited **0**. Full output `/tmp/d45-r2-gate.log`. `git diff --check adba509...HEAD` clean. Round 1 log: `/tmp/d45-final.log`.

```text
test tests::linked_close_keeps_main_approved ... ok
test input_tests::projects::grouped_board_mixes_lanes_and_epic_tiles ... ok
291 passed; 0 failed (window)
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (482 tests, 0 expectations)
Ran 10 tests in 0.284s
OK
```
