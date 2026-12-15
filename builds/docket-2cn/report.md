# docket-2cn — Window text hierarchy

Local branch `fix/docket-2cn-type-hierarchy`: `45457c2` theme and contrast tests, `a63c3d2` role assignments, rendered tests and spec. Merge of `origin/feat/docket-dnc.37.3-split-desk` returned `Already up to date.` No push, PR or ticket close.

## Findings and changes

Confirmed at `a2617f64d81a3049d6184ea45f22a4620e24ce97` with fresh offscreen captures. The fallback really did pair #cdd6f4 with #bac2de and used #89b4fa for both actions and closed. Desktop themes could supply different colours. “Every title” overstated it: Go’s finished epic was already primary, but the static Finished count was blue, as were the clickable Ready and Backlog titles.

The spec makes Mark go and Bring back separate decisions from opening the reader. Following Board and List, titles are primary text at rest across those views, Go, Backlog and Answered. Individually clickable Go and Backlog titles underline and take accent on hover. The law of similarity informed this choice: the filled action and explicit links stand apart from the items being reviewed. Noninteractive labels no longer look like links. Done and Finished use a foreground-derived tone. Existing status meanings, badges, focus and selection remain intact.

Muted now blends toward the background until readable on both cards and window. Tests require 4.5:1 on both, 1.4:1 between primary and secondary in the table, and closed distinct from accent. Independent sRGB check:

| Palette | Muted | Window | Card | Primary vs muted | Closed |
|---|---|---:|---:|---:|---|
| Fallback | #959bb4 | 5.96 | 4.57 | 1.90 | #b2bad6 |
| Desktop dark | #a8aaad | 7.69 | 6.38 | 2.23 | #d6d8d9 |
| Desktop light | #64677e | 4.91 | 4.56 | 1.44 | #64677e |

Where the desktop palette has too little contrast to separate tones, readability takes priority. Closed and muted can coincide; on extreme palettes with only one readable ink the accent distinction may be imperceptible. Status text still names the state.

## Try it

Open a comparison: [dark 658](evidence/dark-658.png), [dark 1198](evidence/dark-1198.png), [light 658](evidence/light-658.png), [light 1198](evidence/light-1198.png). Top row before, bottom after; Board, Go, Backlog left to right. All 24 original 2× PNGs: [before](evidence/before/) and [after](evidence/after/). Look for quieter counts and dates, neutral Done dots and Finished labels, and prominent Mark go / Bring back buttons. In the integrated window hover a Go title: it should underline in accent and open the reader without granting Go.

Reproduce after shots from this worktree with made-up data:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_TYPE_SHOTS="$shots" cargo test -p docket-window --locked type_hierarchy
printf '%s\n' "$shots"
```

Native GPUI test, no browser, preview unit, URL, database, walkthrough or recording. No scratch terminals or desktop windows opened. The fixture's deprecated-coordinator notices and Herdr offline footer appear in both versions and are unrelated to colour.

## Review and verification

Reviewed the three-dot diff from the requested SHA in session.

- Standards: fixed Clippy float arithmetic and binding findings, no exceptions. No state transitions introduced. Ready.
- Spec: initial test failed the foreground separation threshold. Partial light palettes then failed on inherited dark cards, as did a near-limit mid-grey palette. Fixed both, retained regression tests. Board and List needed no title edits. The rendered test asserts visible targets; visual treatment inspected in PNGs. Ready.
- Risk: no change to persistence, wire formats, public API, shared config or concurrency. Theme parsing corrects unreadable foreground/surface combinations in memory only. No open Critical or Important findings. Badge semantics and neighbouring layout/wording tickets not assessed.

Focused run: 5 passed. `docket check` valid, no errors, unrelated claimed/nothing-running warnings. `git diff --check` clean. Pre-existing untracked `tickets/docket-2cn.md` untouched. No remaining build work; coordinator owns publication and close-out.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. 513 Rust passes summed across runs including the separate platform boundary check, 310 window tests. CLI fixture emitted missing evidence/recommendation warnings. Full log in this worktree `target/gate.log`. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
test tests::platform_names_stay_in_platform ... ok
text guard ok (515 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.296s

OK
```
