# Brief: docket-1ph.17

## This build
- Ticket: docket-1ph.17
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.17-icon-build on fix/docket-1ph.17-focus-reason
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.17-icon-build
- Base: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc
- Report: ~/dev/utils/docket/builds/docket-1ph.17/report-r5.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build the owner's pick for docket-1ph.17, "Info icon (mockup)". When a chat starts but can't be brought to the front, the card shows one short line, "Could not bring the chat forward.", with an info icon beside it; the icon's tooltip gives the real reason: Herdr still opening after the wait, the chat terminal exited, or a Herdr error with its text, each ending with what to do (for example "Open Herdr, then press Retry chat."). Today it shows one generic message that hides the cause. Ticket: `docket show docket-1ph.17` (notes: focus itself works on current code, docket-q-1102403d2f0747ff).


## This round
The card line and icon match the pick. Two fixes:

1. **Tooltip placement.** In the 1198 herdr-error picture the open tooltip covers the line it explains ("Could not bring the chat forward." is half hidden) and the footer. The picked mockup shows the tooltip above the line, clear of it. Anchor this tooltip above the icon (or above the line), so the line and icon stay visible while it's open, at both widths; if the window's shared `Tip` can't anchor, add the smallest option it needs and say so. Cover it in the render test (the tooltip's box doesn't overlap the line).
2. **Base moved.** Main is now past 0456d745 (docket-nwi.58 merged). Merge cached `origin/main` (if it doesn't contain "Merge pull request #579", tell me), recapture the five changes with before = that merged main and after = your final head, and update `Captured:` and the manifest (a list of rows).

Rerun the final gate once, then send `[docket-1ph.17 report] PATH`.

## Read first
- `builds/docket-1ph.17/report-r3.md` in the main checkout (this round's findings) and `report.md`/`report-r2.md` (the earlier rounds the owner turned down). The prototype is on branch `archive/design/docket-1ph.17-affordance`; guide only, don't merge.
- The picked design: `docket question show docket-q-b29885a1ff9fa621 --json`.
- `crates/docket-window/src/issue_chat.rs` (`focus_until`, `focus_once`, the failure message) and how the window draws tooltips and icons elsewhere.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-1ph.17

## Skills
- `tdd`, red first: a focus that times out while Herdr is still opening, a terminal that exits, and a Herdr error each give their own reason (the error's text included), shown in the icon's tooltip; the card line stays the same short sentence; a successful focus shows nothing.
- `verify-before-claiming`.


## Decisions already made
- Exactly as pictured (info-icon): the short line, the info icon beside it, the reason in the tooltip; no "Hover for why." words.
- No change to focus timing or retry behaviour.


## Scope and boundaries
In: the failure reasons, the card line, the icon and tooltip, tests. Out: how chats start, terminal choice, Linux focus.
Running siblings: docket-nwi.57 (slot history reads), docket-nwi.58 (window test threads: it may touch window test helpers; keep your test additions self-contained and say which shared test files you touched). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
docket-1ph.17 docket-q-b29885a1ff9fa621 e2a2a6cc91bb9a440d7324491d43800942f6ab8dfbe1b8fbca46ae608b0a0ef5 Info icon (mockup)

## Done when
- The tests above fail before and pass after.
- Recapture the five pictured changes with the same names (card-1198, card-658, still-opening-1198, herdr-error-1198, herdr-error-658), before = main and after = your head. Private headless Sway, made-up data, launcher.json seeded only in the fixture home. Crop tightly. Write `builds/docket-1ph.17/evidence/manifest.json` as a list of rows `{"change":"docket-1ph.17/<name>","before":<abs path>,"after":<abs path>}`, and give `Captured: <main> <head>`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.17 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the pictures, and `## Review notes`. Send `[docket-1ph.17 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.17 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.17-icon-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
