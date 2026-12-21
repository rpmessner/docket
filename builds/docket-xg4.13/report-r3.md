# docket-xg4.13: Aligned integration refresh

## Merge resolutions

| Integration tip | Merge commit | Resolution |
| --- | --- | --- |
| `3abd2c9b` | `08be1c87567c15ee27790c30f80235dc3e5f26bf` | The only textual conflict was `crates/docket-window/src/board.rs`. Kept integration's `State::label()` and the alignment patch's right-only status-column padding and heading probes. In `board/sections.rs`, removed the left inset from the new Ruled list Finished heading without changing the rule, rows, or order. The Finished probe now measures the inner label, so it catches padding on the outer row. |
| `88e64ddc` | `b129504666230ac9ecb4fc6555778c2c58269fd7` | Clean merge. The typed verdict head check changes did not alter the alignment patch. |
| `c22fcdb2` | `e3b7921291b073b5076b66bf2212bc2d8044baba` | Clean merge. `input_tests/wake.rs` auto-merged, preserving the integration fixtures and the alignment regression. Both sides of the final captures show the Needs you tab. |

The alignment patch does not change copy, section order, card height, or actions. The Board order, Finished row styling, standalone ID typography, and decision navigation come from the merged integration branch.

## Evidence

Captured: c22fcdb2ff331906118d90556d1d5f88254671a4 e3b7921291b073b5076b66bf2212bc2d8044baba

- The [manifest](evidence/manifest.json) points to six fresh [before and after pairs](evidence/compare/), at 1198 px split and 658 px single-pane widths, in dark and light. Private headless Sway rendered the same fictional Tide repo on both commits. The binaries used separate Cargo target directories, and the capture command checked each binary's dependency file for its source directory.
- In all four Board pairs, Active, Outside epics, and Finished moved left 8 px. The All chip stayed at x=23. Finished's first ink is at x=24 because of the `F` glyph's side bearing. The rendered test also measures Cross-blocked and Idle in a fixture that shows those sections.
- In all four PR pairs, Pictures, Changes, and Approved on Local went from 12, 20, and 12 px to 16 px each. The card stayed 243 px high. All four final PR card crops match the approved Aligned crops pixel for pixel.
- With integration's Finished padding still present, `cargo test --locked -p docket-window board_section_headings_share_the_outer_left_edge` failed at 658 px with `[23, 23, 23, 31, 23]` against `[23; 5]`. With the fix, `cargo test --locked -p docket-window input_tests::wake::board_` passed all four tests at the first merge. The final gate reran the workspace suite, including the PR inset test at minimum split width with Changes collapsed and expanded, and the existing stationary-action test. The original failing-first checks for both edges are in [round 2](report-r2.md#evidence).

## Review notes

- **Standards: ready.** Reviewed the branch against `9d4c274f` and separated the alignment patch from inherited commits with `git diff c22fcdb2...HEAD`. The resolution uses the existing GPUI layout and bounds probes and adds no dependencies or lint exceptions. `git diff --check c22fcdb2...HEAD` passed. No Critical or Important findings remain.
- **Spec: ready.** The shared edges match Aligned without changing the vertical rhythm or action styles. The Board's ruled Finished row and the Needs you tab differ from the approved mockup because both are already on the integration tip. Neither is changed by this patch. The common edges give the labels and controls a continuous reading line without making them look interchangeable. No new balance, whitespace, grouping, or affordance issue in the captured regions.
- **Risk: not triggered for this patch.** The current-tip diff does not change persistence, wire formats, public APIs, shared config, or concurrency. The verdict changes are inherited, not part of the alignment patch. The workspace gate passed on the combined head.

## Open checks

The pending xg4.35 Fitted layout also touches `pulls/view.rs`. When combining it with Aligned, check Pictures beside a visible Copy number at minimum pane width. The low-contrast Changes background, existing band below the receipt, and F22's raw question IDs are outside this ticket. No browser or installed-user-window check ran. No scratch window or test-agent session remains. Command terminals `t4f6`, `t4fb`, `t4ff`, `t4hf`, `t4hk`, `t4hm`, `t4hr`, `t4jj`, `t4jm`, and `t4jv` exited. The worktree is clean. Nothing was pushed.

## Try it

After the coordinator relaunches the native window, choose a project and open **Board → All**. Check that every section heading starts at the All chip's left edge. In **Needs you**, choose **Pull requests**, then **Review pull requests**. Find an approved card with pictures and compare the right edges of Pictures, Changes, and Approved on Local. Narrow the decision pane and expand Changes to check the same inset when the disclosure wraps onto its own row.

The [native captures](evidence/compare/) are available now. There is no HTTP preview unit, URL, database, browser walkthrough JSON, or recording. The brief calls for native captures and no browser checks.

## Final gate

Run from `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.13 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.13: ok
gates feat/docket-xg4.13-aligned: ok
```

Exit 0 at `e3b7921291b073b5076b66bf2212bc2d8044baba`. [gates.json](gates.json) records the single gate command above. The first attempt timed out waiting for a slot ([log](gate-fail-2.log)). The next attempt was still queued when `c22fcdb2` landed, so I canceled it before merging ([log](gate-fail-3.log)). Neither reached `scripts/gate.sh`. Main-checkout `docket check --json` returned valid with no errors and unrelated tracker warnings.
