# Brief: docket-1ph.4

## This build
- Ticket: docket-1ph.4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/phoneinbox on feat/docket-1ph.4-phone-inbox
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): phoneinbox
- Base: ee9052ddaa91e9a4fefb92d3f67f156688522182
- Report: ~/dev/utils/docket/builds/docket-1ph.4/report-r7.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-1ph.4, **Full-screen detail** (docket-q-97cc477d9f3e4d5b): a read-only Needs you list for a Herdr terminal on the phone, where opening an item shows it on its own screen and Esc returns to the same selected row.


## This round
Recapture only, again. The coordinator committed a root-help fix (inbox folded into the message line) after your last capture, so publish needs pictures at the new head. If main has not moved, step 1 is a no-op. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/phoneinbox merge --no-ff -m "chore(docket-1ph.4): merge main into feat/docket-1ph.4-phone-inbox" origin/main`. Use exactly that title, because publish's review check rejects any other. If the only conflict is your own `tickets/docket-1ph.4.md` and your side differs from main's only in its `stage:` line, take main's side (`git checkout --theirs` that file, then `git add` it) and say so in the report. Any other conflict: stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-1ph.4/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-1ph.4/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-1ph.4 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-1ph.4` and `docket question show docket-q-97cc477d9f3e4d5b` in `~/dev/utils/docket`.
- The design round's report `builds/docket-1ph.4/report.md` (Full-screen detail mockup: queue, queue-wide, partial, pr-detail, owner-refusal, desktop-handoff, plus the shared loading, empty, failure and partial states) and its design pack under `builds/docket-1ph.4/evidence/`. Its prototype is on local branch `archive/design/docket-1ph.4-phone-inbox` for reference; don't merge it.
- How Needs you is assembled today (questions, steps, pull approvals) so the terminal list reads the same records.


## Tickets
docket-1ph.4

## Skills
- `tdd` at the CLI seam: the list and detail render from fixture records at 40 and wide columns.
- `implement`, `code-review`, `ux-critique` on terminal captures, `verify-before-claiming`.


## Decisions already made
- Full-screen detail as pictured; read-only: owner-only actions show the refusal pictured, desktop-only items show the hand-off pictured. Keep the selected row when Esc returns.
- Terminal captures with made-up data at 40 columns and wide, after at your merged head (no before: it's new). Merge the current integration tip before the final capture.
- Until docket-nwi.31 lands, every test and gate runs with a scratch XDG_RUNTIME_DIR and HC_SOCKET and no real hc on PATH. If the gate fails only on pull::observations::tests::records_pin_changes_..., rerun once (known flake, docket-p9m.19.8).


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-1ph.4 docket-q-97cc477d9f3e4d5b b6e42ae0d526ac02188d7a667fa1e5493bd5121d3781822334e941cd17037780 Full-screen detail

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.4 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-1ph.4 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/phoneinbox. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
