# docket-1ph.4 — Recapture after the root-help fix and a main merge

Captured: 95bae44f9792765f56b9073db38e6d1b27c5e597 09ee3302484500ae01c7f6352f432247952cc1f4

Merged `origin/main` (95bae44f) with the required title `chore(docket-1ph.4): merge main into feat/docket-1ph.4-phone-inbox`. The merge was clean: no conflicts, so the `tickets/docket-1ph.4.md` rule did not apply. No code changes by me; the worktree is clean at `09ee3302`.

## Evidence

Built the locked CLI at the merged head (`cargo build -p docket-cli --no-default-features --locked`, niced, 3 jobs). `origin/main` has no `inbox` command, so Before is `new` for all seven rows, as in the earlier rounds. The unchanged `.pi/capture-inbox.py` rendered the same fictional records in private headless Foot/Sway at 40×36 dark and 60×36 light, with the same crops. I did not touch the owner's window. Sway and Foot exited cleanly and no processes of mine remain.

I rebuilt the shared-states collage as loading|empty over error|partial-zero (`+append`, then `-append`). It matches the accepted file exactly: 1148×1776, 52411 bytes, AE 0. Installed all files in `evidence/` under their existing names. The manifest paths and keys are unchanged, so the manifest has the same content.

## Pixel differences from accepted After images

`magick compare -metric AE OLD NEW null:` against the accepted files in `evidence/` and against the round-6 captures:

| Change | Different pixels | Due to main |
| --- | ---: | --- |
| queue | 0 | None |
| queue-wide | 0 | None |
| partial | 0 | None |
| pr-detail | 0 | None |
| owner-refusal | 0 | None |
| desktop-handoff | 0 | None |
| shared-states (collage) | 0 | None |

The four collage sources (loading, empty, error, partial-zero) also have AE 0 against the round-6 captures. Their `shared.png` files in `evidence/` were mockup-era images, so I compared against round 6 instead. Nothing differs, so there are no pixels to explain. The root-help fold and main's changes don't change any inbox picture.

## Review notes

- **Standards / Spec / Risk:** no code changed this round, and the merge was clean. The pictures are identical to the accepted ones. Esc retention and handset controls were not retested. The gate was not run; publish runs it.

## Try it

From `~/dev/utils/phoneinbox`, run `python3 -B .pi/try-inbox.py --40`. Down then Enter opens a question full-screen; Esc returns to the highlighted row. No preview, walkthrough or recording applies.
