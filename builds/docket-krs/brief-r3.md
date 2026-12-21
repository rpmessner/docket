# Brief: docket-krs

## This build
- Ticket: docket-krs
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-krs on feat/docket-krs-resend-notice
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): undelivered
- Base: e13c246c978a0b66b9be9b1e702f17956dfa0367
- Report: ~/dev/utils/docket/builds/docket-krs/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-krs as the owner picked (Resend notice): implement the picked option from its design round exactly as pictured, take before/after captures matching the picked pictures and gate.


## This round

Your pull request #469 conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: #466 (p9m.13 pull rows), #470 (p9m.19.4 score-only week), #468 (1ph.1 step mark) and #471 (p9m.19.2 claims) just merged; tip now 28856c2b. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun scripts/gate.sh through closeout gate. Because docket-nwi.31 is still open, run tests and the gate with a scratch XDG_RUNTIME_DIR and HC_SOCKET and no real hc on PATH. If the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-krs` in `~/dev/utils/docket`; docket-8cn's and docket-8pu's reports under `builds/` (the retry cap and the deferred-notice store's capped state).


## Tickets
docket-krs

## Skills
- `prototype` on branch `design/docket-krs-undelivered`; `design-pack`; `ux-critique` on every option; `ui-patterns` for the wording of the not-delivered state and whether it offers a resend.
- `verify-before-claiming`.


## Decisions already made
- Retry timing, the cap, and notice wording and routing don't change. Picture: the card after a delivered approval (unchanged), after the cap with the notice not delivered, and after a later resend succeeds.
- Unmerged neighbours change the same card: xg4.35 (held; trims padding, Copy number into the header), xg4.13 (#450; right-edge insets), p9m.13 (design picked soon: carry and blocker lines under the status), d9w (#451; Pull requests move into Needs you). Picture on today's card and put the new line where p9m.13's lines go (under the status) unless you have a better reason.
- Offer two options only where there's a real fork (for example whether the card offers a Resend control). At most 8 changes per option. Pictures go in builds/docket-krs/evidence/<change>/<option>.png plus before.png, 1198 dark and 658 light. Made-up data only.
- Report options, change keys and your recommendation in builds/docket-krs/report.md and send me its path. The cached origin ref is current; builds can't fetch. Don't push.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-krs docket-q-c82ee7f1829b9a85 f9f97ab0d50415a09565bfe3ffebfb988f5bc7b82ec6b7d485d1f54ad5f2d778 Resend notice

## Done when
- Final gate, after merging the integration tip, from the main checkout's root: `cd ~/dev/utils/docket && timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-krs --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Native before/after captures with made-up data in private headless Sway at the current tip and your head, in builds/docket-krs/evidence/<change>/{before,after}.png with a manifest.json; put 'Captured: BASE HEAD' in report.md.
- Report sent as `[docket-krs report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-krs --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-krs. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
