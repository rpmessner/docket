# docket-xg4.13 — Aligned

## Changed

- `crates/docket-window/src/board.rs`: Board section labels now start at the All chip’s outer left edge. The status columns keep their right padding and alignment with the counts.
- `crates/docket-window/src/pulls/`: Pictures, the ready Changes disclosure, and the approval receipt on the project PR card share a 16 px right inset. The action controls shift without shrinking their layout slots. The evidence label and expanded checklist retain their panel padding. The combined All projects PR list is unchanged.
- Copy, section order, card height, and actions are unchanged in the approved views.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc ed123a06e79b9950ccc5e1ecd1068c38f0b95037

- [Manifest](evidence/manifest.json) and [native before/after captures](evidence/compare/) cover all six approved keys: 1198 px split and 658 px individual panes, in dark and light. Private headless Sway rendered the same fictional Tide fixture on the integration tip and final HEAD.
- Native pixel check: Active and Outside epics moved left 8 px; Finished and the All chip stayed put. In all four PR captures, the three right insets changed from `12 / 20 / 12` to `16 / 16 / 16` px. The card measured 243 px high on both sides. All four final PR card crops are pixel-identical to the approved Aligned card crops.
- Rendered RED on tip layout: `board_section_headings_share_the_outer_left_edge` reported `[31,31,31,23,31]` vs `[23;5]` at 658 px; `ready_pull_card_controls_share_a_sixteen_pixel_right_inset` reported `[12,20,12]` vs `[16;3]`. GREEN on final HEAD: `cargo test --locked -p docket-window input_tests::wake::board_` (4 passed) and `cargo test --locked -p docket-window input_tests::wake::marked_pull` (11 passed). The PR test approves a scratch PR and measures the collapsed and expanded Changes disclosure, including its wrapped row at the minimum split.
- The first full gate caught `stationary_actions_and_guarded_approval`: an intermediate action-row margin left the approval text a fraction of a pixel short at minimum width. `ed123a06` shifts the controls without reducing their available width. The focused test and final full gate passed. First failure retained in [gate-fail-1.log](gate-fail-1.log).
- Main checkout `docket check --json`: valid, no errors, five unrelated warnings. Worktree clean. No scratch windows remain; no child agent sessions. Finished command terminals: `t3tw`, `t3tx`, `t3tz`, `t3v0`, `t3v1`, `t3v2`, `t3v3`, `t3v6`, `t3v7`, `t3v8`, `t3vt`, `t3vw`, `t3vx`.

## Review notes

- **Standards — ready.** No open Critical or Important findings. Used existing GPUI styles and rendered bounds probes; no lint exceptions, new dependencies, or state changes. The follow-up keeps the combined evidence panel’s existing entry point and scope.
- **Spec — ready.** The two approved edges match at both widths and in both palettes. Composition: no new issues with balance, whitespace, rhythm, or grouping (the shared edges make the sections and controls easier to follow, per continuity). Board differences from the approved crops are confined to the animated Building icons. The low-contrast Changes background and the existing lower band remain as picked; neither is in scope for this patch. No browser or installed-user-window check.
- **Risk — not triggered.** No persistence, wire format, public API, shared config, or concurrency changes. The layout regression found on the first gate is fixed and retested.

## Remaining integration checks

- Read-only `git merge-tree --trivial-merge` reports no textual conflicts with the three local neighbour branches. **xg4.28 / #446** adds `.px_2()` to the new Finished heading in `board/sections.rs`; preserve Aligned’s outer edge when integrating that renderer. **xg4.35 / Fitted** shares `pulls/view.rs`; verify Pictures beside a visible Copy number at minimum pane width after combining. The two pending designs were not visually co-tested. **xg4.36 / #442** changes ID typography in the standalone renderer; no shared layout hunk.
- No push, PR, install, or merge performed. Commits: `629e7cb8` (alignment and regression tests), `ed123a06e79b9950ccc5e1ecd1068c38f0b95037` (preserve minimum-width action slots).

## Try it

After the coordinator relaunches the native Docket window, open a project’s **Board → All**. Check that the section headings start at the All chip’s left edge. In that project’s **Pull requests**, find an approved card with design evidence and compare the Pictures, Changes, and Approved on Local right edges. Narrow the decision pane and expand Changes to check that the disclosure keeps the same inset on its own row. No HTTP preview unit, owner, URL, database, or browser walkthrough/recording: this is the native window, and the brief calls for no browser checks. The native comparison above is available now.

## Final gate

From `~/dev/utils/docket`, at clean branch HEAD `ed123a06e79b9950ccc5e1ecd1068c38f0b95037`, already based on the cached integration tip:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.13: ok
gates feat/docket-xg4.13-aligned: ok
```

Exit 0. The single listed gate command and passing HEAD are recorded in [gates.json](gates.json).
