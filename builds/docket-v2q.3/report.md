## Summary

The colored pill now hugs its text. Its right edge stays next to Refresh, and a transparent slot holds the project name still. Footer ages reserve unpainted space too. At 658 px the footer now shows `3 running · repo 3/6` in full instead of `3 running…`.

Commits on `fix/docket-v2q.3-far-header-steady`:
- `32e66245` reserves timer space and prevents the offline notice from breaking inside elapsed phrases.
- `f6e73165` stabilizes connected footer controls by measuring labels with the actual names and a wide sample age.
- `08d2309a403a31f97f14f5b44fdb1a5a71c00d30` moves spare width outside the colored pills, keeps their right edges anchored and fits the remote running count.

## Evidence

`evidence/manifest.json` lists eight connected before/after pairs from `Request::Shot`. All eight after images were recaptured. At 658 the plain `read 9s ago` pill now measures 69 px instead of the previous revision's 128. At 1h it measures 91 px. Both end at x=561; Refresh starts at x=570. The running label now gets 113 px rather than 64, the same as at 1728. The footer has no painted timer slots.

`connected-bounds.csv` gives x, y, width and height for each case. The original connected layout was measured with the same clock and probes; blank before fields denote new slot and running-label probes. Two pages × eight clock values × 21 widths = 336 connected frames. Widths: 658, 700, 740, 768, 800, 820, 840, 859, 860, 880, 900, 920, 940, 960, 980, 1000, 1024, 1100, 1198, 1440, 1728. All 3,968 non-pill bounds matched the 1s baseline. In all 336 frames, the colored pill retained its original natural size and ended at the fixed slot's right edge.

Positions in px, before series at 1s, 9s, 10s, 59s, 1m, 10m, 1h, 10h. After values are constant.

| Element | Original | After |
|---|---|---:|
| 658 project name x in strip | 410,407,403,401,395,388,385,378 | 345 |
| 658 Refresh / project shortcut x | 570 / 19 throughout | 570 / 19 |
| 1198 Resume coordinator x | 222,222,222,222,215,223,237,245 | 276 |
| 1198 Use this one x | 454,454,454,454,447,455,469,477 | 509 |
| 658 Use this one x | 150,150,150,150,143,151,165,173 | 205 |

At 1440 and 1728 the strip project name also moved 32 px before; now x=1127 and 1415. Refresh stayed at 1352 and 1640. The plain pill appears on narrow decisions pages; split pages show ticket age. Live coordinators have no age. Both timed footer variants are covered. The ended footer changed height at 800 and 820; the candidate footer at 859, 860 and 880. All five now stay put. No connected green strip height change was observed even before the fix. The connected vertical reflow came from the footer resizing the desk.

Capture measurements: green strip height / desk top y, natural pill width / right edge, adjacent footer action x (Resume or Use this one), and footer height. Arrows are original → final. Strip and pill columns apply to both.

| Page, width, age | Strip / desk y | Pill w / right | Action x | Footer h |
|---|---|---|---|---|
| Go 658 9s | 32 / 135 | 69 / 561 | 150 → 205 | 58 → 58 |
| Go 658 1h | 32 / 135 | 91 / 561 | 165 → 205 | 58 → 58 |
| Board 820 9s | 32 / 135 | 106 / 723 | 222 → 18 | 42 → 58 |
| Board 820 1h | 32 / 135 | 128 / 723 | 18 → 18 | 58 → 58 |
| Go 880 9s | 32 / 134 | 106 / 783 | 454 → 205 | 42 → 58 |
| Go 880 1h | 32 / 134 | 128 / 783 | 165 → 205 | 58 → 58 |
| Board 1198 9s | 32 / 90 | 106 / 1101 | 222 → 276 | 42 → 42 |
| Board 1198 1h | 32 / 90 | 128 / 1101 | 237 → 276 | 42 → 42 |

Offline at 658 the strip / desk top changed from 48 / 151 at 9s to 68 / 171 at 10s before; now 68 / 171 throughout. At 1198 both stayed 48 / 106. The offline regression includes zero seconds through one week.

## Review notes

In-session review against `8231333585d7a0eda8b82ee639f8e8f96e7611d2`:

- Standards: resolved earlier Clippy warnings. No new state transitions, lint exceptions or dependencies. No open findings.
- Spec: fixed the missed connected horizontal movement and footer reflow, then the oversized pill backgrounds and clipped running label. New assertions failed on the prior revision for the fixed painted width and the 64 vs 113 px status width. `connected_timer_bounds` now checks natural pill growth, fixed right edges, surrounding bounds and full status width at six widths. The 21-width sweep is recorded separately above.
- Risk: no wire, persistence, public API, config or concurrency changes. Local, compact and waiting build indicators retain their previous sizing. The shared local age formatter still uses system time. Extremely long names and native macOS font metrics were not tested.

## Try it

After coordinator installation on my_mac, select desktop and watch the project name, Refresh and the footer across 9s/10s and a minute boundary. Only the pill's left edge should follow the text. Check Work approvals at 658 for the full running count and an ended coordinator or candidate near 820–880 for a steady desk. Live owner check remains.

In the worktree run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked input_tests::machines::studio::`. Set `DOCKET_CONNECTED_SHOTS` to an empty absolute directory for the eight connected PNGs. Native GPUI only; no browser preview, database, seed, walkthrough or recording applies.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Window: 633 passed, 0 failed. `text guard ok (1067 tests, 0 expectations)`. Python: 10 and 23 tests, both OK. Log: `target/hug-gate.log`. Main checkout `docket check`: valid, no errors, unrelated ticket warnings. Clean worktree. Scratch commands t2fh, t2fj, t2fk, t2fm, t2fn, t2fp, t2fq, t2fr, t2ft exited. No scratch windows or agents remain.
