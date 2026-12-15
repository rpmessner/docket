# docket-akf.1 — final

`fix/docket-akf.1-wording-pass` at `726e2d7abf7ee295da3a6c5924d5d565db914cfc`. Commits `f043574`, `12477a7`, `5a855fd`, `4dab8e7`, merge `726e2d7` of split-desk `36f6902`. No push, PR or ticket close. Tracked files clean. Pre-existing untracked `tickets/docket-akf.1.md` untouched. No scratch terminals, owner windows, or browser services used.

## What changed

- Applied the whole table per `docket-q-bba6aa1ecc7e89fb`. Work approvals replaces Go in the window. New keeps Approve and Keep in Backlog. Older rows use Awaiting approval or Blocked, awaiting approval, with Approve and Move to Backlog. Ready on the Board still means unblocked. Graph actions and receipts read Approve N and Approved N. Direct and inherited labels are Approved and Approved via, with Withdraw approval and Approve separately. Backlog offers Use epic approval and Approve. The project picker still uses Bring back for repos. No epic means a missing epic.
- By the law of proximity, both kinds of rows put actions below the text, and Approve all ready sits above only the eligible section, after New and Finished epics. Undo and errors remain visible outside the scroll area. On a narrow decision strip use the arrow with the pending count to reach hidden tabs.
- Board decision confirmed by t1fx before moving the card: Building groups claimed work. An ended turn still has a terminal awaiting its coordinator, not a dependency or a new dispatch opportunity. Rows and tiles agree. Neutral `turn ended · awaiting coordinator` distinguishes it from a live turn. Capacity counts only live turns. Pickup and Stalled still report the stopped turn.
- Your steps and the ticket reader omit the generated Resume line for the same ticket, not substantive instructions. Board tiles omit empty lane grids and contradictory Done counts. Outside epics keeps standalone tickets accessible without counting them as finished epics. Integration PR 154 supplies neutral Finished captions.
- Rechecked Graph (`unmarked`, not `undecided`), Remote Confirmed (local date and time, no raw timestamp), and README (All projects already describes both panes). Updated README with the four questions, action names and lane distinction, and updated the spec.

## Evidence and review

Before `/tmp/akf1-before/`, after `/tmp/akf1-integrated/`, at W = 658 and 1198. Compare `s2p-after-W.png` (fixture filename on both sides), `watch-board-W.png`, `watch-go-W.png`, `steps-final-list-W.png`, `W-mixed-board.png`, `W-Board.png`, `W-Graph.png`, `W-confirmed.png`, `watch-inherited-W.png`. After montage `/tmp/akf1-integrated.jpg`. All use offscreen generated fixtures.

Reviewed against `759f7bd9ba53936ad5b0bb70c37764db6f8eedd2` and isolated the ticket diff against `36f6902` after the merge.

- Standards: no open findings. Retained integration padding, foreground colour and coordinator behaviour, using the approved labels. No new state transitions, lint exceptions or protected file changes in the ticket diff.
- Spec: observed failing rendered checks for the original layout, lane, steps and grouping, then for the new tab name. Fixed the old ticket-reader assertion that expected the placeholder. The longer tab can move behind the existing arrow at 1198. Tested the pending badge and revealed it before clicking in affected tests. No open ticket requirements.
- Risk: no CLI strings changed. `docket go`, JSON names, warning text for control clients, journal reasons, agent delivery and persistence stay as before. Tests distinguish selectable window warnings from wire warnings, and owner notifications from exact agent messages. Batch preview, stale write refusal, cancellation, undo, inheritance, capacity and owner trial checks passed. The shared remote age lookup and failure label both use the new tab name. No open Critical or Important findings.

`docket check` in the main checkout returned valid, no errors, 26 warnings unrelated to akf. `git diff --check 36f6902...HEAD` clean. No remaining build work; coordinator owns publication and ticket close-out.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 on the integrated tree. Full log `/tmp/akf1-merged-gate.log`. Selected output:

```
test result: ok. 326 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.36s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (557 tests, 0 expectations)
Ran 10 tests in 0.274s
OK
```

## Try it

From `/home/rpmessner/dev/utils/docket-wordingpass`:

```sh
d=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_DECISION_SHOTS="$d" DOCKET_WATCH_SHOTS="$d" DOCKET_FINISHED_SHOTS="$d" DOCKET_MACHINE_SHOTS="$d" DOCKET_STEP_SHOTS="$d" cargo test -p docket-window --lib --locked -- new_backlog_decisions ended_turn_on_go_and_board finished_epic_views finished_epic_follows far_answers steps::clicks owner_trial go_wording_on_graph_and_reader
printf '%s\n' "$d"
```

Open the PNGs there. Work approvals should show Approve all ready below New, the stopped card should count toward Building while Builds reads 0/8, the monitor step should have no resume line, and Finished should count only one epic on the mixed Board. Native GPUI tests seed their own checkouts. No preview unit, URL, browser walkthrough, database, video or recording command applies.
