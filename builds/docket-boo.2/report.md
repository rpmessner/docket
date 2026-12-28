# docket-boo.2: Pull requests and start order

`docket ticket-state` now reads the approval for the listed PR head, the merge blocker if there is one, and the machine's slot order. Human `docket stalled` prints only Stuck tickets and ends with `N stuck`. `docket stalled --json` still uses the existing tool report, byte for byte against the saved fixture. No window code changed.

## States and JSON

All cases go through `docket_core::ticket_state::decide`:

| Evidence | State | Relevant JSON |
| --- | --- | --- |
| The listed head awaits Approve, including when an earlier approval no longer covers it | Blocked | `"reason":"Review the pull request","cause":{"kind":"pull","url":"https://github.com/example/alpha/pull/1"}` |
| An approved pull must wait for another ticket to merge | Blocked | `"reason":"Waiting for another ticket to merge","cause":{"kind":"ticket","id":"alpha-2"}` |
| The listed head is approved | Finishing up, then Stuck at two hours | `"reason":"Approved"`, with `started_at` set to the recorded approval and `age_seconds` set to its age. A known conflict adds `"conflict":true`. |
| The pull can merge without approval | Finishing up, then Stuck at two hours | `"reason":"Ready to merge"`, with `started_at` set to the opening time, when known. |
| A slot was granted but the build hasn't started | On deck | `"reason":"Starting","deck":{"kind":"starting"}` |
| A slot ran out unused | Stuck | `"reason":"Got a slot but didn't start"`, no deck place. |
| The ticket is in the line | On deck | `"deck":{"kind":"queued","place":2}`. A finishing job says `Continues a build`. |

`slot_order` is `fresh`, `unavailable`, or `not_configured`. An unavailable order gives no places. A matching PR hold stops blocking in the projection once the PR is approved. The hold file remains untouched. An unrelated wait still blocks.

Each project reports `github.status`, `github.last_observed_at`, and `github.age_seconds`. The reusable GitHub reader retains its last successful answer in memory and doesn't advance its merge-stall clock while the forge is unavailable. A cold CLI invocation reports `unavailable` with both time fields null. Home stores nothing on disk. The future window can retain the reader to display `Last read N min ago`; no window uses it yet.

## Evidence

- **December 26 replay.** Skills #386 (`sk-xr6.108`), #396 (`sk-04s.4`), #397 (`sk-xr6.112`), and #398 (`sk-4v2.2`) all return Stuck and `Approved 5 h ago` at 21:41 UTC. #398 appends `(conflict)`. None has an owner-wait cause. The fixture uses historical heads and stages from the saved build loops, opening times from the coordinator's GitHub extract, and the upper bound of the 16:40:30–45 UTC approval range recorded in the `docket-aub.1` research. It does not claim exact per-PR approval times or replay the receipt store itself.
- **On deck.** The scratch binary showed `alpha-1` at machine place 2 when reading only Alpha. That read created no slot history. The next real `docket capacity --json` recorded `beta-1`, then `alpha-1`. Reading Alpha again showed Starting. The same test aged the grants and verified Stuck with no place and unchanged journal bytes.
- **Pinned approval.** The compiled CLI test used a fake forge and a real scratch receipt. It checked owner wait, approved without deleting the hold, blocked by `alpha-2`, owner wait after a changed head, and a cold GitHub outage. A separate test double went fresh → unavailable → fresh and verified the retained age and frozen clock.
- **Legacy tools and read-only behavior.** `scoped_queues_share_one_observation_and_keep_repo_slot_order` compares `docket stalled --json` to `crates/docket-cli/tests/fixtures/unscoped-stalled.json` as bytes. The repeated-read fixture checks that `ticket-state` and human `stalled` leave the journal unchanged and issue no Herdr write commands.
- **Red then green.** The core PR tests first returned the build failure or failed to turn Stuck at two hours. The core slot test first returned Finishing up for a granted slot. The compiled preview first returned `unranked` instead of place 2. The historical fixture first printed bare `Approved`; the forge double first reported `unavailable` instead of the last reading, 240 seconds old. All now pass. The final focused run passed 10 core state tests, 62 CLI unit tests, 33 stalled tests, and 4 ticket-state integration tests. `docket check` in the main checkout was valid with zero errors and 11 ticket warnings.

The historical read-only filename scan `find ~/dev/utils/skills/.git/docket/approvals/rpmessner/skills/{386,396,397,398} -maxdepth 2 -type f | sort` was refused with `BLOCKED: docket-owner.py: Only the docket window writes approvals. The owner approves on docket's Pull requests tab.` I did not retry it. The coordinator supplied the source facts for the fixture instead.

## Review notes

- **Standards.** Extended the existing ordered state rules and `docket_fsm` projection rather than adding separate CLI rules. Moved forge refresh and slot projection into their own files. Fixed the lint findings in the preflight; no open findings.
- **Spec.** Checked rows 7–11, their overlaps, approval invalidation, and decisions 5, 8, and 14. A merge dependency and a merge-ready verdict are mutually exclusive. The slot projection settles overlapping lapse and queue evidence before `decide` runs. No open findings in this slice.
- **Risk.** The slot preview uses the existing ranker with passive hold and history reads. It takes no machine lock, drops the proposed journal lines, and sends no notices. The PR reader shares the pinned verdict logic but never runs merge cleanup or authorizes a merge. The scratch tests, saved JSON comparison, and the recorded slot, collision, carry, and external merge-policy checks passed. No open findings.

Shared files for docket-boo.3: `crates/docket-core/src/ticket_state.rs` and `crates/docket-cli/src/ticket_state.rs`. `Cause::Pull` supplies the URL; its project is the containing report project. Blocked groups and window wiring remain in their own tickets. I did not force an outage on live GitHub or drive a window.

## Try it

No app preview, database, or walkthrough for this CLI-only slice. In a terminal in a tracked project, run the worktree's `target/debug/docket ticket-state --json` to see PR reasons and machine-wide places. Run the same binary as `docket stalled` on a TTY to see only Stuck rows and the count. Use `--json` for the unchanged tool report.

## Final gates

Passing HEAD: `22093a63eb9b5941450f10afa808f3505c50b732`. Worktree clean. All six commands exited 0. Recorded in `~/dev/utils/docket/builds/docket-boo.2/gates.json`.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.2 --gate-timeout 7200 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh' \
  --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-collisions/verify-collisions.sh' \
  --gate 'timeout 600 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-carry/verify-carry.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'
```

The workspace gate passed formatting, clippy, the no-desktop build, workspace tests, cargo-deny, the lint floor, the text guard, and both Python suites. It took 2,455 seconds, including 1,447 waiting for a gate slot. Final output: `gates feat/docket-boo.2-pr-state: ok`.

Herdr command terminals, all exited: `t9gz`, `t9h1`, `t9h3`, `t9h8`, `t9hb`, `t9j0`, `t9j5`, `t9j8`, `t9jq`, `t9jy`, `t9k7`, `t9kg`, `t9kk`, `t9kn`, `t9kp`, `t9kq`, `t9ks`. No child agents or scratch windows ran.
