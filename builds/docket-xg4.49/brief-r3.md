# Brief: docket-xg4.49

## This build
- Ticket: docket-xg4.49
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-xg4.49-narrow-build on fix/docket-xg4.49-withdrawn-narrow
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.49-narrow-build
- Base: b0731817059d58c9b8c74145e63ee9b9914a483e
- Report: ~/dev/utils/docket/builds/docket-xg4.49/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build the owner's pick for docket-xg4.49, "Two-line row (mockup)". In a narrow Answered side panel (`decision_width() < 500`), a withdrawn question shows its title on the first line, cut with an ellipsis, with the chevron at the right, and the ticket, Withdrawn pill and date on a second line. The wide layout and the expanded detail stay as they are. Ticket: `docket show docket-xg4.49`.


## This round
The pictures match the pick. Also crop tighter: from the filter chips down to the last row, not the whole panel. Main moved under you (docket-1ph.16 and docket-nwi.56 merged), and a picture pull request is stopped at push when its capture predates the base. So:

1. Merge cached `origin/main` into your branch (`git merge origin/main`; fetch may fail from builds, so if `origin/main` doesn't contain "Merge pull request #575", tell me instead of guessing). Resolve any conflict narrowly.
2. Recapture all five changes (same names) with before = the merged main commit and after = your final head; update `Captured:` and the manifest (keep it a list of rows).
3. Rerun the final gate once and send `[docket-xg4.49 report] PATH`.

No other changes.

## Read first
- `builds/docket-xg4.49/report.md` in the main checkout: the design round's findings. Its prototype is on branch `archive/design/docket-xg4.49-withdrawn-narrow`; use it as a guide only and don't merge it.
- The picked design: `docket question show docket-q-0c36e184dfa1beb4 --json`.
- `withdrawn_row` in `crates/docket-window/src/answered/withdrawn.rs` and the answered rows' `roomy` cut beside it.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-xg4.49

## Skills
- `tdd` at the window input-test seam. Red first: in a panel about 290 px wide, the withdrawn row's title gets the row's width (not 42 px) and the facts sit on a second line; at a wide panel the one-line layout is unchanged.
- `verify-before-claiming`.


## Decisions already made
- Exactly as pictured: two lines below 500 px, 60 px row, the same shape for short titles.


## Scope and boundaries
In: `crates/docket-window/src/answered/withdrawn.rs` and its tests. Out: answered rows, the expanded detail, the wide layout approved in docket-xg4.27.
Running siblings: docket-1ph.16 (Answered history rows for timed-out answers, `crates/docket-window/src/answered/`), docket-nwi.56 (slot ask message). Expect overlap with docket-1ph.16 in `answered/`; keep your change narrow and say which files overlap. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-xg4.49 docket-q-0c36e184dfa1beb4 933fbdc5348d8aad48132c1f732ecb6b9dca68a94c647de53a080e94681051d7 Two-line row (mockup)

## Done when
- The tests above fail before and pass after.
- Recapture the five pictured changes with the same names (narrow-long-1198-dark, narrow-short-1198-dark, narrow-long-1198-light, narrow-expanded-1198-dark, wide-658-light), before = main and after = your head. Use a private headless Sway, made-up data, and launcher.json seeded only in the fixture home. Crop tightly to the panel. Write `builds/docket-xg4.49/evidence/manifest.json` with absolute paths, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.49 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-xg4.49 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.49 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-xg4.49-narrow-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
