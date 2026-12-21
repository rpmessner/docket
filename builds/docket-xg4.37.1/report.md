# Build report: docket-xg4.37.1

The Board puts confirmed capacity waits in **Slot wait**, between **Ready** and **Building**. The card keeps its Ready ring and approval mark. The muted Layers mark reads **Waiting for a slot** on the wide Board and **Slot wait** on the narrow Board. **Blocked only** hides the slot lane. An unset build limit still shows **Builds: set limit** in Blocked. The slot lane disappears when empty.

## Evidence

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 171e6d3772fee76078ddec50212d276bcd0c5c55

- [Capture manifest](evidence/manifest.json): native Docket at 1198 × 900 dark and 658 × 900 light. Both binaries rendered the same fictional Atlas repo in private headless Sway. The capture script checked the running window's source SHA for every frame. Blocked drops from three cards to two, and Slot wait gets one. The owner-held card stays in Blocked.
- RED: `cargo test --locked -p docket-window input_tests::wake::pickup_rows` initially failed with `missing Slot wait (1)` and showed the waiting card in Blocked. GREEN: `cargo test --locked -p docket-window -- input_tests::graph_stages input_tests::wake::pickup_rows` passed all five tests after the Board target fix. `pickup_rows` checks lane order, counts, card placement, filter behavior, and the unset-limit case at both widths.
- `cargo test --locked -p docket-core graph::dashboard` passed 12 tests. `docket check` in the main checkout returned valid with no errors. Existing tracker warnings remain.
- All capture PIDs exited. The only Docket window on Hyprland belonged to the normal session. No interactive test agents were started.

## Review notes

### Standards

No open Critical or Important findings. The typed `Lane` keeps a capacity wait out of the ticket state enum. Card layout and input validation use the same Board headers. Fixed a Clippy warning in the rendered test probe without a suppression. No unrelated cleanup or state-machine changes.

### Spec

The lane order, counts, card marks, and narrow label match **Separate Slot wait lane**. The empty lane is hidden, as specified in the design pack. The xg4.37 words and xg4.24 marks are unchanged. The epic map still uses its existing four-state summaries. This change is to the Board's card lanes, not those summaries or the dispatch queue.

### Risk

The first full test run caught four `graph_stages` failures. Board target validation paired cells with List columns, so inserting Slot wait shifted Building out of the lookup. All four tests passed on the exact base. They pass again after `control.rs` pairs Board cells with their own headers. Test proof: level 4. The native `ui send graph atlas-1` and `ui send board` capture route also passed at both widths. The legacy projection still has four columns. No persistence, wire message, shared configuration, or concurrency change. No live Herdr, screen reader, or forced-colors check.

### Rendered UX

No lane issue in composition, type, or color. The Layers mark sits close to its reason (Law of Proximity), and the Ready ring matches Ready cards (Law of Similarity). The neutral heading and text distinguish the lane without relying on color. At 658 px the five columns wrap titles more than the old four-column Board, as pictured. The short reason fits on one line.

## Differs from the pictures

- The current app shows the Atlas coordinator chip, a lower decision count, and `1 stalled` with this fixture. The coordinator chip truncates the epic title at 658 px. The footer's **Focus** action and stalled chip also overlap at that width in both native revisions. A separate footer fix should reserve room for the action and chip before allocating space to the scope text. Neither issue comes from the new lane.
- Current filter controls are wider. The lane row starts one pixel lower than in the selected picture. The 658 px card widths and the 1198 px card widths match the picture.

## Final gate

Passing HEAD: `171e6d3772fee76078ddec50212d276bcd0c5c55`. The cached integration tip was already an ancestor. Commits: `c08f8a1a`, `b936591b`, `171e6d37`.

Exact gate command list, in order: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

From the main checkout in Herdr terminal `t4zg`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.37.1 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.37.1: ok
gates feat/docket-xg4.37.1-slot-lane: ok
```

Exit 0. See [gates.json](gates.json). The earlier Clippy warning and Graph regression are in `gate-fail-1.log` and `gate-fail-2.log`. No remaining implementation work.

## Try it

Open the [1198 dark pair](evidence/board-slot/1198-dark/) and the [658 light pair](evidence/board-slot/658-light/). In each `after.png`, **Export the weekly report** is in **Slot wait**, while **Confirm the rollout date** stays in **Blocked**.

To replay the native afters, run this from the build worktree. The script seeds a throwaway Git repo and closes the private Sway display after capture.

```sh
python3 target/slotlane-capture.py after target/docket-slotlane-head "$(mktemp -d)" --source-sha 171e6d3772fee76078ddec50212d276bcd0c5c55
```

No devserve unit, URL, database, browser walkthrough, or video applies to this native window check.
