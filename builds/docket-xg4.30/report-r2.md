# Quiet bars · docket-xg4.30

## What changed

The local Timeline now aligns titles, with approval beside the ticket ID and status on line two. The header is just the four-key legend; `¹` explains one-commit idle time on hover. Commit is a rounded tile, Idle a square tile with a tick, and No activity a short gray bar. One centered dot marks a bucket with events. Its tip names every event, with exact dates when days are grouped. Row membership, row order, date span, event rules and the remote Timeline are unchanged.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 475b15544b4bb630a69d28cade0a7c0c700c1966

Five native before/after PNG pairs under `builds/docket-xg4.30/evidence/compare/<key>/{before,after}.png`:

| Key | Window | State |
|---|---|---|
| `day-cells` | 1198×800 dark | Legend, aligned rows and three marks |
| `dark-658` | 658×800 dark | Narrow view with inherited approval and 12 buckets |
| `light-1198` | 1198×800 light | Light marks and legend |
| `light-658` | 658×800 light | Narrow light view |
| `day-tip` | 1198×800 dark | Hover over the first row’s commit-plus-note day; before has no day tip |

Same fake `papertrail` repo and private headless Sway on both sides. ImageMagick `compare -metric AE` returned zero differing pixels against the approved Quiet bars in all five Timeline crops. The crop excludes surrounding app chrome, which now includes Pairing.

- **RED on the integration tip:** `cargo test -p docket-window --locked quiet_timeline -- --nocapture` failed all three first tests as intended: title edges at 108px and 175px, the old date range still visible, and the old commit fill instead of the approved blue.
- **GREEN:** `cargo test -p docket-window --locked timeline` passed 24 tests. These cover rendered geometry at both widths, all three paint states, Idle tick and event dot, both palettes, the one-commit tip, commit-plus-note and grouped event tips, and existing zoom, triage and remote behavior.
- **Native build:** `cargo build -p docket-cli --locked` passed with warnings denied. `docket check` in the main checkout returned `valid: true`, zero errors and existing tracker warnings.

## Review notes

- **Standards — ready.** The first gate caught unchecked pixel-reserve arithmetic, a disallowed fixture write and lint warnings. Fixed in `475b1554`; workspace Clippy and the final gate passed. Bucket assignment is shared with the old render path; the new paint and tooltips are local. No new workflow state.
- **Spec — ready.** The five Timeline crops match the picked pictures. Layout, rhythm, density and typography match at both widths, including the complete pictured approval labels. The mark shapes and dot match the approved light/dark palettes and retain their measured contrast. Hover displays the approved tip; the pointer affordance and its limitations are unchanged from the mockup. No brand lens; no project brand references were identified in the design round.
- **Risk — not triggered.** No persistence, wire format, public API, shared config or concurrency changes. Focused tests also exercised existing local interactions and remote Timeline tools.

## Remaining work

No gaps in the approved pictures. Keyboard and non-hover access to day details, arbitrary-theme contrast, and extreme metadata lengths remain outside this pick. Long IDs or inherited approval labels can still ellipsize. No product behavior was added for those cases.

## Commits and final gate

- Implementation and window tests: `1d3e57ff166c4c3840ea5441f810e471c296fd9d`
- Lint fixes and passing head: `475b15544b4bb630a69d28cade0a7c0c700c1966`

Ran from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.30 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The single recorded gate command exited 0 at the passing head; receipt: `builds/docket-xg4.30/gates.json`. Final output:

```text
check_gate docket-xg4.30: ok
gates feat/docket-xg4.30-quiet-bars: ok
```

`git diff --check` passed; worktree clean. No interactive test sessions. Scratch command terminals for coordinator retirement: `t3q6`, `t3q7`, `t3qk`, `t3qp`, `t3qv`, `t3qz`, `t3r2`, `t3r6`, `t3rz`. All exited; no scratch windows remain.

## Try it

Open the built native window with `~/dev/utils/quietbars/target/debug/docket ui` and choose Local → Tickets → Timeline. Look for aligned titles and one legend line; hover `¹` or a day with a dot for details. This uses the build binary without installing it.

To reproduce the fixture captures instead, from the worktree run `python3 /tmp/docket-xg4.30-capture.py after target/debug/docket /tmp/quiet-bars-check`. The runner seeds a temporary Git repo, saves PNGs, and closes its private window. No devserve unit, owner, URL, database, browser walkthrough or video: this is a native window and the brief calls for captures, not browser checks.
