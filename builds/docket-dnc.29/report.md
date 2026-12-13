# docket-dnc.29 — Question badges

Built on `feat/docket-dnc.29-question-badges` in `/home/rpmessner/dev/utils/docket-badges`. Clean worktree; no push or PR.

- `aff75ca398b2c0e45b8d4031f926df83f15c6f66` — shared count, both bars, state and GPUI coverage.
- `d67236ad4a511c5ce12820a4ae5e07e1e8526e8b` — independent question refresh, watcher test and scroll clipping fix.

The model already loaded every repo. The old shared watch reloaded tickets on a question edit, and opening a question store also loads tickets. The window now keeps validated stores for the lifetime of each full snapshot and watches their question directories separately. On a question event it re-lists all stores in the background, not tickets. `ui state` exposes exact counts in `waiting_by_repo`, keyed by configured root rather than potentially ambiguous basename.

## Evidence

Relative to this report: `evidence/atlas.png` (Board, 3 and 9+, footer 3), `evidence/harbor.png` (Questions, footer 9+, heading 12), `evidence/state.json` (3 and 12). The initial capture showed clipped circles. After compensating for the switcher's scroll clip, the final captures show full circles with the buttons in place.

With atlas selected, a CLI ask in harbor, withdrawal, then 12 asks produced 0 → 1 → 0 → 12 without switching; atlas stayed at 3. The GPUI test covers an actual answer with the inactive ticket directory unavailable, checking the refreshed record is Answered, not simply missing. Receipt/Leaving tests check heading and wire counts through overlapping responses including set-aside. No questions touched in real repos.

Both scratch windows ran silently on workspace 15 and were closed. Checked `hyprctl clients -j | jq '.[]|select(.class=="docket")|.pid'` against `/proc/<pid>/environ`: none used `/tmp/dnc29.m8oU05/run`.

## Review against e090cde9a75facd578698a24c84be07e7dc60496

- Standards: ready. No outstanding findings. Uses the existing feedback machine, theme and watch primitives. No new dependencies, lint exceptions or protected-file edits.
- Spec: ready. The heading, buttons and wire use the same count. Zero hides; 1–9 display exactly; only the circles cap at 9+. Fixed the clipping found during visual review. No outstanding findings.
- Risk: the new state field defaults when absent. Full reloads replace the question task; an overlapping local write forces a fresh read. No outstanding blockers. Cost scales with all question files on each debounced question refresh; not benchmarked on large archives.

For a Herdr hint under decision 22b, external glue could read `docket ui state`, map roots to live terminals by checkout, and show a transient count on the associated tab. Keep the data in docket, clear stale hints when the window disappears, and make no Herdr call from the badge code. Not built.

## Verification

`docket check` valid, `git diff --check` clean. Final `scripts/gate.sh` exited 0 (51 window tests passed). Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (150 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.225s

OK
```

## Try it

The scratch repos remain available for Ryan. To open the isolated demo yourself:

```sh
D=/tmp/dnc29.m8oU05
B=/home/rpmessner/dev/utils/docket-badges/target/debug/docket
env WAYLAND_DISPLAY="$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" XDG_RUNTIME_DIR="$D/run" XDG_CONFIG_HOME="$D/config" XDG_STATE_HOME="$D/state" "$B" ui
```

Expect atlas 3 and harbor 9+. Select harbor and click Questions: the footer shows 9+ and the heading shows 12. Switch back to atlas. In another shell, ask in the scratch harbor repo:

```sh
(cd /tmp/dnc29.m8oU05/harbor && env -u HC_TERMINAL_ID /home/rpmessner/dev/utils/docket-badges/target/debug/docket question new --ticket harbor-b41 --kind confirm --title 'Another preview' --ask 'Publish?' --recommend Yes --evidence harbor-b41)
```

The count is capped visually; check `XDG_RUNTIME_DIR=/tmp/dnc29.m8oU05/run /home/rpmessner/dev/utils/docket-badges/target/debug/docket ui state` for harbor 13. For a visible increment instead, select harbor, then ask in atlas using `atlas-ko3` for both ticket and evidence. Atlas should change from 3 to 4 without switching. Close the demo when finished.
