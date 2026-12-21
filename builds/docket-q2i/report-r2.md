## Summary

Tickets: docket-q2i
Design: docket-q2i docket-q-edd907fa57ad822b e0bc5d507b21d32102ea762a886e2c7e4eaef851c107080536d620282ca75ee4 Tiles

No epic keeps its counts. Below it, up to three tickets open directly in the reader: Needs you, then Building, then In review. The shared selector excludes closed and parked work. It uses waiting questions, open steps, owner holds, Board build state and the open pull feed. Local and far adapt their own data and navigation to one renderer. Updated the No epic rule in `docs/specs/docket.md`.

Visual change: docket-q2i/two-658: two named tiles at narrow width.
Visual change: docket-q2i/two-1198: the same tiles with state at the right edge.
Visual change: docket-q2i/seven-658: Needs you first, three tiles and View all 7 in flight inside the viewport.
Visual change: docket-q2i/seven-1198: the same cap and link; 42 closures remain a count.

**Overflow uses the nearest existing List views**, not an exact in-flight filter. Local opens No epic with open statuses; far opens the selected project's open List. Both can include other open tickets. No new List control.

## Try it

Native GPUI, no browser, preview unit, database, walkthrough or video. In `~/dev/utils/docket-q2i` run:

```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 Q2I_OUT="$out" cargo test -p docket-window --locked --lib standalone
ls "$out"
```

Expect three passing tests and five PNGs. The tests seed temporary projects and exercise reader and List clicks. In the installed build, open Board on a project with at least three epic pages and standalone work. Under Outside epics, click a name to read it, or use View all when four or more qualify.

## Evidence

Captured: 8231333585d7a0eda8b82ee639f8e8f96e7611d2 6780fda806124468b9a5a64eb27f7bf9b2640a88

`evidence/manifest.json` has exactly four pairs. Before captures used the unchanged Board with the same fixture harness. All five final Request::Shot images were recaptured byte-identically after the focus fix. ImageMagick found no before/after pixel changes through the bottom of No epic at either width. Compared with the pinned Tiles images at `e87d700aded703666b69ec1b63bd696436c47e43`, excluding surrounding decision badges and footer counts that reflect the real fixture state:

| Change | Before | After | Comparison with pick |
| --- | --- | --- | --- |
| docket-q2i/two-658 | ![before](evidence/two-658-before.png) | ![after](evidence/two-658-after.png) | Board identical, including both names and IDs. |
| docket-q2i/two-1198 | ![before](evidence/two-1198-before.png) | ![after](evidence/two-1198-after.png) | Board identical, including right-hand states. |
| docket-q2i/seven-658 | ![before](evidence/seven-658-before.png) | ![after](evidence/seven-658-after.png) | Only third tile text differs (564×26 at 31,667). Link fits. |
| docket-q2i/seven-1198 | ![before](evidence/seven-1198-before.png) | ![after](evidence/seven-1198-after.png) | Only third tile text differs (1104×26 at 31,606). Same alignment and cap. |

The round staged a review in third place. The brief ranks builds ahead of reviews, so both seven-ticket shots show docket-98h Building there instead of docket-tn7 In review.

![Far Board, studio_mac](far-1198.png)

The far snapshot has a live docket-21m and an unrelated PR. It shows only the build, not Local's review. No separate far tile layout.

Final gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 634 passed, 0 failed, 0 ignored. Advisories, bans, licenses and sources OK; lint floor OK (68 entries, 6 crates); boundary passed; text guard OK (1068 tests, 0 expectations); Python 10 and 23 tests OK. Full output: `~/dev/utils/docket-q2i/.pi/gate-final.log`. Main `docket check`: valid, no errors, unrelated warnings. Clean worktree. No child terminals or scratch windows launched.

## Merge Danger

**Door:** two-way. Revert the two commits; no migration.

**Blast Radius:** Board. Graph passes no supplemental content. The existing lane links still use their original List preset.

## Review notes

Reviewed `8231333585d7a0eda8b82ee639f8e8f96e7611d2...6780fda806124468b9a5a64eb27f7bf9b2640a88` in session.

- **Standards:** fixed lint findings and replaced the ignored capture with a regular layout test and optional saving, as agreed. No suppressions, new state machines or mock labels in production. No open blocking findings.
- **Spec:** fixed an important split-far focus issue at `machines/view/tickets/board.rs:174`. Work approvals could retain focus after clicking a tile. Reproduced before fixing; reader and overflow now tested from that state. The broader List fallback and third-row ordering are described above.
- **Risk:** no changes to persistence, wire format, public API, shared configuration or concurrency. The far adapter uses snapshot rows and existing machine navigation, not a local checkout. Existing workspace tests and far action checks passed.
- **Not verified:** live Herdr/GitHub traffic, physical remote hardware, manual keyboard traversal or a live multi-project session. No further build work pending. Coordinator owns publication and ticket close-out.

Commits: `59f9752fc62c87d7231c87e7603004c60e815b5e` (tiles, tests and spec), `6780fda806124468b9a5a64eb27f7bf9b2640a88` (split-far focus and regression checks). No push or PR.
