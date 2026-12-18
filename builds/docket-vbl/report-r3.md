# docket-vbl · Stage 2 closeout report (integration merge + evidence manifest)

Captured: 67668606b50646939b06fc6cc4eb2d8d0122e616 13baaa5c87aacc9f4e3bff69edf0bc8c35e5273b

## Summary

Merged `origin/feat/docket-dnc.37.3-split-desk` through `67668606b50646939b06fc6cc4eb2d8d0122e616` (covering PRs #342–#350: `docket-xg4.9`, `docket-iim`, `docket-56b`, `docket-xg4.4`, `docket-xg4.7`, `docket-xg4.14`, `docket-xg4.3`, `docket-xg4.6`, `docket-xg4.5`) into `feat/docket-vbl-signed-far-approval`, preserved both the signed far approval Destination card and all newly landed Pull requests / update-pill / scroll-cue behaviours, replaced loose `shots/` with `~/dev/utils/docket/builds/docket-vbl/evidence/` + `evidence/manifest.json`, recaptured Before at `67668606` and After at `13baaa5c`, and passed + recorded the final gate at HEAD under `gate.lock`. No push, PR, merge, ticket status change, or edit to `dotfiles`/`skills` was performed.

See [report-r2.md](report-r2.md) for the full architecture, `verify-merge`, `dotfiles`/`skills` audit, `code-review`, and Rule 1 follow-up details.

## New commits since report-r2.md

- `aa11bd1c` — merge of `c3af265c3f3115478a220ae0919232c088c568b7` (zero conflicts; preserves `docket-xg4.14`, `docket-xg4.3`, `docket-iim`, `docket-56b`, `docket-xg4.4`, `docket-xg4.7`, `docket-xg4.9`)
- `5cd5fa3e` — `fix(docket-vbl): guard update relaunch while signed far approval is in flight` (`Machines::has_pending_write` now also checks `self.signed_approvals.has_pending()` so `docket-iim`'s click-to-relaunch update pill never interrupts an in-flight `Busy` signed approval)
- `13baaa5c` — merge of `67668606b50646939b06fc6cc4eb2d8d0122e616` (zero conflicts; preserves `docket-xg4.6` request button and `docket-xg4.5` scroll edge cue)

## Evidence manifest & captures

Saved under `~/dev/utils/docket/builds/docket-vbl/evidence/` (not committed in the worktree; old loose `shots/` removed), with `~/dev/utils/docket/builds/docket-vbl/evidence/manifest.json` containing 8 `{change, before, after}` rows (= 16 screenshots total, within `design_review.rs`'s 16-screenshot limit):

| Change | Before (`67668606`) | After (`13baaa5c`) |
| --- | --- | --- |
| `docket-vbl/setup-1198` | `before-pulls-1198.png` | `after-setup-1198.png` |
| `docket-vbl/ready-1198` | `before-pulls-1198.png` | `after-ready-1198.png` |
| `docket-vbl/ready-658` | `before-pulls-658.png` | `after-ready-658.png` |
| `docket-vbl/busy-1198` | `before-pulls-1198.png` | `after-busy-1198.png` |
| `docket-vbl/unknown-1198` | `before-pulls-1198.png` | `after-unknown-1198.png` |
| `docket-vbl/stale-1198` | `before-pulls-1198.png` | `after-stale-1198.png` |
| `docket-vbl/receipt-1198` | `before-pulls-1198.png` | `after-receipt-1198.png` |
| `docket-vbl/receipt-658` | `before-pulls-658.png` | `after-receipt-658.png` |

Validated `manifest.json` against `closeout.py::prepare_pictures` rules (8 unique `docket-vbl/*` keys, 16 valid PNGs, distinct before/after) and visually inspected the captures.

## Verification & recorded gate

- Merged targeted window tests (`far_pull_card`, `signed_far_approval`, `update_pill`, `header_note`, `zero_waiting`): 14/14 passed, 0 clippy warnings.
- Final gate run and recorded via `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-vbl --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh")` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:
  - Recorded HEAD: `13baaa5c87aacc9f4e3bff69edf0bc8c35e5273b`
  - Gate command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
  - Result: `check_gate docket-vbl: ok` / `gates feat/docket-vbl-signed-far-approval: ok` (exit 0)
- Clean worktree (`git status` empty); zero scratch windows opened.
