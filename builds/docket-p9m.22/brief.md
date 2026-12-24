# Brief: docket-p9m.22

## This build
- Ticket: docket-p9m.22
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-p9m.22-open-prs on proto/docket-p9m.22-open-prs
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.22-open-prs
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-p9m.22/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-p9m.22: pictures of the Pull requests screen showing open pull requests docket did not open or cannot approve, each with its title, branch, target, the plain reason it has no Approve, and a way to open it on GitHub. Today they are dropped and appear nowhere. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-p9m.22` in `~/dev/utils/docket`, including the owner's words ("a bug/gap in process if we have a bunch of open PRs hanging out on the remote and i have zero visibility through docket") and the cause (`allows_pull` in `crates/docket-core/src/pull/receipt/store.rs`, `is_epic_close` in `crates/docket-core/src/pull/rules.rs`).
- The Pull requests screen code in `crates/docket-window/src/pulls/` on `main` (Fitted header, project type label, requirement chips, Pictures list) and how needs-you counts are made.


## Tickets
docket-p9m.22

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the reason wording.
- `verify-before-claiming`.


## Decisions already made
- Showing a row never gives it Approve. The approval rules do not change.
- Two reasons to cover with made-up data: a branch docket has no record of (opened outside docket), and a pull request into `main` rather than the work branch. Fixture: two ordinary approvable cards plus one of each unapprovable kind.
- Show at least two clearly different options: (a) the same list, with the reason where Approve would be; (b) a separate group below the approvable ones, for example "Not opened by docket". For each, say whether the rows count toward needs-you (the footer or tab count), and show that count in the picture.
- What a row offers: Open on GitHub. Recording a pull request from the window is out of scope for these pictures; note it in the report if one option makes it natural.
- No tab bars in new UI; one button does one thing.
- States at 1198 dark and 658 light, plus `before.png` per state (today's screen on the same fixture, where the two rows are missing).
- Crop every picture tightly to the list, so options differ at a glance; keep the Review desk out of frame. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-p9m.22/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings in the same folder: docket-p9m.23 (send-back card pictures round), docket-xg4.35 (card header and Copy icon, finishing). Others: docket-e7x.5, docket-p9m.19.9, docket-nwi.35, docket-nwi.40.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-p9m.22/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-p9m.22 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, whether it counts toward needs-you, your `ux-critique` findings and recommendation, and your answer to the ticket's process half (refuse, or record at creation, a pull request a coordinator opens outside `closeout.py publish`).
- Report sent as `[docket-p9m.22 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.22 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.22-open-prs. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
