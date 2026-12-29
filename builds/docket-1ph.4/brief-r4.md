# Brief: docket-1ph.4

## This build
- Ticket: docket-1ph.4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/phoneinbox on feat/docket-1ph.4-phone-inbox
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): phoneinbox
- Base: ee9052ddaa91e9a4fefb92d3f67f156688522182
- Report: ~/dev/utils/docket/builds/docket-1ph.4/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the owner's pick for docket-1ph.4, **Full-screen detail** (docket-q-97cc477d9f3e4d5b): a read-only Needs you list for a Herdr terminal on the phone, where opening an item shows it on its own screen and Esc returns to the same selected row.


## This round
The coordinator is t5cg. Publishing needs the comparison captured at the exact merged head. The coordinator merged `main` (29730edb, pull request 505: tests and a skill only) into your branch and resolved one conflict in `crates/docket-platform/Cargo.toml` by keeping both sides' features: the merge commit is 3131ee0cbbb5c75ce7697ee452767cc809a261f9. Review that resolution first (`git show 3131ee0c -- crates/docket-platform/Cargo.toml`); if it is wrong, say so and stop.

1. Don't merge anything else. Rebuild at 3131ee0c and recapture every After in `builds/docket-1ph.4/evidence/manifest.json` with the same fixtures, sizes and crops, overwriting the files it names; Before cells stay `new`.
2. Compare each new After with the previous one with `magick compare -metric AE` and report the counts (expected 0).
3. In `builds/docket-1ph.4/pr.md`, change only the Captured line to `Captured: 29730edbf4c0191cd17c404208c147a63857b16d 3131ee0cbbb5c75ce7697ee452767cc809a261f9`.
4. No gate; publish gates. Send `[docket-1ph.4 report] ~/dev/utils/docket/builds/docket-1ph.4/report-r4.md` to t5cg. Don't push.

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
