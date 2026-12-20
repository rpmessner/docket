# Board sections: Ruled list

The local single-repo Board now orders sections Active → Cross-blocked → Idle → Outside epics → Finished. Finished uses thin rules, one-line titles, and right-aligned `N of N done` counts. All starts with the three most recent finished epics. `Show all N` and `Show fewer` keep their state per repo for the life of the window. The Finished chip still lists every finished epic without a disclosure.

Graph, All projects, remote Boards, the Board inside an epic, and the grouping rules are unchanged. The status marks and standalone ticket typography belong to the other Board tickets. Existing copy and Close epic actions remain available.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 3dddfd23d20cf98cb1d2c8467957ae30e60df571

| Approved change | Before | After |
|---|---|---|
| Compact, 658 dark | `evidence/compare/compact-658/before.png` | `evidence/compare/compact-658/after.png` |
| Compact, 1198 light | `evidence/compare/compact-1198/before.png` | `evidence/compare/compact-1198/after.png` |
| Expanded, 658 dark | `evidence/compare/expanded-658/before.png` | `evidence/compare/expanded-658/after.png` |
| Expanded, 1198 light | `evidence/compare/expanded-1198/before.png` | `evidence/compare/expanded-1198/after.png` |
| Urgency order, 1198 dark | `evidence/compare/urgency-order/before.png` | `evidence/compare/urgency-order/after.png` |

Private headless Sway ran both binaries against the same synthetic `atlas` repo. The expanded afters used a real pointer click; the before had no disclosure. The compact before hides the two Building cards below Finished; both cards are visible ahead of Finished in the afters. All five Finished crops differ by **zero pixels** from the approved Ruled list pictures (`magick compare -metric AE`). The Pairing chip appears in both product revisions and was not changed here.

Hierarchy, spacing, row typography, color and density match the approved layout. The disclosure retains the pictured underline and surface fill. Its semantics are Button with expanded state; Enter and Space both work. The filled, underlined treatment noted in the design round is unchanged. A style change would need a separate pick. No brand files were present for a separate brand review.

## Review notes

- **Standards:** No open Critical or Important findings. The Compact/Expanded transition is declared in `board/sections.rs`. Rendering and keyboard reveal consume the same scroll row order. Clippy caught a clone used only by the test build and two similar test variable names; both were fixed before the passing gate.
- **Spec:** No open Critical or Important findings. The five pictured cases, all eight under the Finished filter, tab/repo retention, and keyboard reveal in a short window passed. The disclosure is not shown for three or fewer entries. A closed epic uses its closure date; an epic awaiting closure uses its latest direct child closure. No change was made to other Board views or beyond the approved layout.
- **Risk:** No persistence, wire, external API, shared configuration or concurrency changes. Expansion is scoped to the repository path in memory; the rendered test opens a second repo and verifies its compact state before returning to the original expanded repo. The full workspace gate passed.

## Checks

- RED: `cargo test -p docket-window --locked finished_sections` against the baseline renderer failed all seven initial tests on the old section order or missing header/disclosure. The fixture orders epic IDs opposite their close dates, so reopening the old sort would fail the rendered row order assertions.
- GREEN: `cargo test -p docket-window --locked board_lanes` passed 26 tests with warnings denied. The final gate reran the workspace tests. `docket check` in the ticket checkout returned `valid: true`, no errors, and unrelated ticket warnings.
- Passing HEAD: `3dddfd23d20cf98cb1d2c8467957ae30e60df571`. Commits: `ab9155b5`, `277cb0b8`, `3dddfd23`. The cached integration tip was already an ancestor and stayed at the captured base. The worktree is clean; nothing was pushed or merged.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.28 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'git diff --check 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD'
```

```text
check_gate docket-xg4.28: ok
gates feat/docket-xg4.28-ruled-list: ok
```

`gates.json` records both commands with exit 0. No Pi test sessions were started. Finished command terminals: `t3q0`, `t3q5`, `t3qh`, `t3qj`, `t3qm`, `t3qn`, `t3qr`, `t3qw`, `t3r1`, `t3r3`, `t3r5`, `t3r9`, `t3rb`, `t3rc`, `t3rf`. The live scratch Docket window was closed; only the pre-existing Docket window remains in Hyprland.

## Try it

Run `python3 ~/dev/utils/ruledlist/.pi/ruled-list-preview.py`. The launcher was tested on workspace 15. It seeds a fresh `atlas` repo and starts the worktree binary there without stealing focus. In workspace 15 select **atlas → Board → All**. Expect five sections ending in Finished with three ruled rows. Click **Show all 8**, check that there are eight and that **Show fewer** collapses them, then click the **Finished** filter and check that all eight remain without a disclosure. Close the scratch window when done.

No devserve unit, URL, database, browser walkthrough JSON, or video: this is the native Docket window and the brief specifies no browser checks. The launcher uses a private repo, config, state, and runtime socket. Reproduce the screenshots locally with `.pi/ruled-list-capture.py`; the ten PNGs above are the recorded visual evidence.
