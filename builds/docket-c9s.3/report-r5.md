# Work approvals: tip merge resolved; gate blocked on main

Merged `7a422b75ccd0770afece2a6110f3cbfde73ea1b8` into the PR branch in `f781e27465cc84723269fa4742c538ac55b66fc0`. The first parent is PR head `a54efc8cc8a08650c78d553d784c425f5be93faa`. The merge keeps Compact lines alongside main’s defect pictures and keeps main’s remote `Building` classification with the row context attached. The board-lane capture test keeps its existing geometry assertions; its fixture is taller so the row still fits. No push or PR update; worktree clean.

## Evidence

Captured: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 f781e27465cc84723269fa4742c538ac55b66fc0

Refreshed the four before/after pairs and three extras listed in `builds/docket-c9s.3/evidence/manifest.json`. Private headless Sway, same invented Relay tickets and empty Herdr fixture, 1198 dark and 658 light. The merged binary came from the gate build, with its test client pointed at the private fixture. The four Before crops and six of seven After/extra crops match round 4 pixel for pixel. The narrow expanded crop differs only within its bottom 12px, around the last answer and lower edge; the answer is fully visible. The shared notice above the pane moved the rows down, outside the crops. All scratch window PIDs are gone; no test-agent sessions were started.

42 focused window tests passed (`initline`, `new_decisions`, `defect_pictures`, `open_build`, `input_tests::ledger`, `input_tests::machines::studio`). The earlier failing-first evidence for the five context tests is in `report-r2.md` and `report-r3.md`; this merge round adds no new tests. Final diff whitespace check against current main passed. Main-checkout `docket check`: valid, no errors, eight advisories.

## Review notes

- **Standards:** No Critical or Important findings. The conflict resolutions compose the existing renderers and preserve main’s picture visibility guards and ledger precedence. No new transitions, lint exceptions, or protected-file changes.
- **Spec:** No open findings. The collapsed and expanded captures show the agreed facts, full-width answers, and wrapped long values; the standalone ticket has no empty groups. The approval, backlog, ledger, and defect-picture tests passed. Live pairing was not exercised; the paired fixtures passed.
- **Risk:** No persistence, wire format, public API, shared config, or concurrency changes in this feature diff. The focused tests exercised the picture viewer and the approval/ledger controls with the context present. The two pre-existing window failures below remain open under `docket-p9m.25`; neither test was changed.

Follow-ups: a read-only queue forecast that does not imply a reservation, and explicit provenance for who raised a ticket, when, and from what source.

## Try it

From the build worktree, run the private native fixture and open `.pi/capture/proposal-658-light-after.png`. On **Stop duplicate webhook retries**, look for the aligned facts and full-width answers below. The command seeds a temporary ticket repo and closes the window. No preview unit, URL, database, browser walkthrough, or video applies.

```sh
python3 .pi/capture-context.py .pi/recapture-r5/after-docket after 658 .pi/click --tab 510 182 --tab 440 390 --tab 575 228 --proposal 39 471
```

## Final gate

Ran once in Herdr `t7d2` from the main checkout at HEAD `f781e27465cc84723269fa4742c538ac55b66fc0`:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The sole listed gate command is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Format and strict Clippy passed. The window suite reported 1108 passed and exactly the two already reproduced on main:

- `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content`
- `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`

Cargo exited 101; closeout exited 1. The gate stopped before its remaining steps, so there is no passing receipt for this head. Full output: `~/dev/utils/docket/builds/docket-c9s.3/gate-fail-1.log`. Remaining: take the `docket-p9m.25` fix and rerun the full gate before publication.
