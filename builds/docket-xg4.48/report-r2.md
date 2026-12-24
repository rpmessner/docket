## Summary

On the Graph, a deferred ticket without an open blocker now says **Backlog** and uses the muted color and stack icon. Open blockers, closed parents and holds retain precedence. The Graph legend, breadcrumb and epic picker use the same mark, and the Graph counts Backlog separately from Blocked.

Tickets: docket-xg4.48
Design: docket-xg4.48 docket-q-4dbfc42101517861 70be029cc7643083fa7af710713f7a5669e914ceead8f8fe808e6d0aa28050ac Muted Backlog (mockup)
Visual change: docket-xg4.48/backlog-and-blocked-1198-dark: Three deferred cards turn muted; the real blocker stays red.
Visual change: docket-xg4.48/backlog-and-blocked-658-light: Same cards in the narrow light window.
Visual change: docket-xg4.48/blocker-wins-1198-dark: A deferred ticket with an open prerequisite stays red beside the muted Backlog card.
Visual change: docket-xg4.48/blocker-wins-658-light: Same precedence in the narrow light window.

## Try it

Run `~/dev/utils/docket-worktrees/docket-xg4.48-backlog-muted/target/debug/docket ui` and open **Tickets → Graph** on an epic with deferred work. At readable zoom, compare a deferred card with no open dependency against a genuinely blocked card. Expect a muted stack and **Backlog** on the first card and red **Blocked** on the second. The legend explains both marks. No preview remains open. This is a native app: no devserve unit, owner, URL, database or browser walkthrough. The private Sway capture command seeds the fixture itself: `python3 /tmp/docket-xg4.48-capture-r2.py target/debug/docket after` from the build worktree.

## Evidence

Captured: 178db9e8f56b7ed44f3cf5523db252f2f4bf4dd9 35ba0be8a388ee914e2c4d9da0aa99baca69d381

| Change | Before | After |
| --- | --- | --- |
| `backlog-and-blocked-1198-dark` | [before](evidence/backlog-and-blocked-1198-dark/before.png) | [after](evidence/backlog-and-blocked-1198-dark/after.png) |
| `backlog-and-blocked-658-light` | [before](evidence/backlog-and-blocked-658-light/before.png) | [after](evidence/backlog-and-blocked-658-light/after.png) |
| `blocker-wins-1198-dark` | [before](evidence/blocker-wins-1198-dark/before.png) | [after](evidence/blocker-wins-1198-dark/after.png) |
| `blocker-wins-658-light` | [before](evidence/blocker-wins-658-light/before.png) | [after](evidence/blocker-wins-658-light/after.png) |

- [Manifest](evidence/manifest.json) has all eight absolute PNG paths. Native captures used the same fictional tickets, dimensions and zoom within each pair. `launcher.json` was seeded only under the disposable fixture home. `python3 /tmp/docket-xg4.48-verify-r2.py` verified that the Ready card, Blocked card and connecting edge are pixel-identical in all four pairs. Muted ink on the card fill measures 6.91:1 dark and 5.90:1 light. At 658 px the state and edge marks fit on one row. All private compositor and window processes exited.
- Red (`t7jd`): `cargo test --offline --locked -p docket-core --lib graph::tests` failed `deferred_without_an_open_blocker_is_backlog` with `Blocked` vs. `Backlog`. The unchanged controls passed before and after: `open_blocker_wins_over_backlog`, `unblocked_ticket_stays_ready`, and `closed_parent_blocks_open_and_deferred_children`. `cargo test --offline --locked -p docket-window --lib input_tests::graph_backlog` failed `graph_card_labels_backlog_without_hiding_real_blockers` at the Backlog label and `graph_counts_backlog_separately_and_explains_its_mark` at the Backlog legend entry.
- Green: `cargo test --offline --locked -p docket-core --lib graph::` passed 23 tests; `cargo test --offline --locked -p docket-window --lib graph` passed 64. Both red window tests passed at both widths. Additional tests cover a foreign blocker opening/closing, an unreadable hold, unchanged Ready and serialized state, camera attention and motion.
- `docket check` in the main checkout returned `valid: true`, with no errors and unrelated claim warnings. Base-to-head `git diff --check` passed; worktree is clean.

### Final gate

Passing HEAD: `35ba0be8a388ee914e2c4d9da0aa99baca69d381`. The exact and only gate recorded in [gates.json](gates.json) is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. The receipt references tracking base `d1d3a1c422bf105c9dd77117cd6b3c0012752c4c`; the pictures and review use the brief's launch base. I did not merge or fetch.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.48 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t7kk` exited 0. Output: `check_gate docket-xg4.48: ok`, `gate: slot 2 of 3 after 8s wait`, `gates fix/docket-xg4.48-backlog-muted: ok`. The previous attempt at `e990d117` failed Clippy on fixture writes and untyped JSON; `35ba0be8` fixes only those tests. The full gate then passed at the new HEAD.

## Merge Danger

**Door:** Two-way. **Blast Radius:** Graph. No persistence or wire-format change. Commits: `e990d11728004ebb8adde1a6bfe0feda0e01807f`, `35ba0be8a388ee914e2c4d9da0aa99baca69d381`. The only path shared with docket-c9s.9 at review time is `crates/docket-window/src/graph.rs`. No product work remains on this head; integration belongs to the coordinator.

## Review notes

- **Standards:** No open Critical or Important findings. `eligibility_with_parent` reuses the repository's blocker resolver rather than copying checks into the card. `DiagramState` is a projection, not a new transition. Fixed the test fixture and JSON lint findings from the first gate.
- **Spec:** No open Critical or Important findings. Counts and legend are covered through native input tests; the epic picker calls the same count renderer. The camera keeps Backlog below Ready and Blocked. List filters/presets, approval/display filters, the List epic-progress Blocked badge, and epic-map grouping still use the shared work state. Board lane counts still exclude parked tickets before tallying; the Backlog tab still reads repository Backlog records. These readers do not receive `DiagramState`.
- **Risk:** No open Critical or Important findings. `the_diagram_does_not_change_shared_or_serialized_state` passed against the real ready query and serialized CLI node: the same ticket renders Backlog in the native diagram, stays excluded from Ready, and still serializes as `blocked`. No desktop install, live owner-hold screenshot, browser or macOS visual check was run.
- Terminals: baseline `t7j7`, red `t7jd`, before capture `t7jf`, focused checks `t7jt`/`t7jz`/`t7k0`, captures `t7k1`/`t7kn`, failed and final gates `t7k2`/`t7kk`, lint confirmation `t7kj`. All have exited. No child agents were started.
