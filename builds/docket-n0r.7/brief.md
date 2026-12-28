# Brief: docket-n0r.7

## This build
- Ticket: docket-n0r.7
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.7-ticket-rules-design on design/docket-n0r.7-ticket-rules
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.7-ticket-rules-design
- Base: ba5498a30834db773d2bd0acc1049355d15c9e12
- Report: ~/dev/utils/docket/builds/docket-n0r.7/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-n0r.7: stricter or looser rules for one ticket than its project, shown on the ticket's page. Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-n0r.7` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decision 11) and design pack `docs/specs/project-settings.design.md`.
- The open ticket page in `crates/docket-window/src/view/` (find the ticket detail view and its Approval/Go area), and the merged settings screen (`view/picker/settings/`, #624) for the step names and option labels.


## Tickets
docket-n0r.7

## Skills
- No tests: a throwaway prototype.
- `design-pack` for this ticket (add a section to the pack), `prototype`, `ux-critique`, `ux-laws` on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- States to picture: no difference from the project; stricter; looser; both (stricter on one step, looser on another). Each shows who set the exception.
- A looser exception is an owner record agents can't write; an agent can make a ticket stricter. Show what an owner sees; if the picture needs to show a refusal, keep it plain.
- The merge answer names the exception as its reason: show where that reason appears.
- A looser rule applies at once, even to a running build: the change control must say so before it's saved.
- Use the settings screen's step names and option labels, not raw identifiers. No tab bars. Tight crops. One control does one thing.
- Offer 2 options only where the layout genuinely differs (for example inline on the ticket page vs. a small panel); otherwise one and say why.


## Scope and boundaries
- A throwaway prototype in the real window's code (preferred), with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Write files with the edit tool only.
- Running siblings: docket-n0r.6 (design round, settings history), docket-n0r.13 (install setting), docket-n0r.15 (model defaults page).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- Design pack section in `~/dev/utils/docket/builds/docket-n0r.7/evidence/design-pack.md`.
- At most 16 pictures. Save each as `.pi/design/docket-n0r.7/<change>/<file>.png`, one folder per state (for example `none-1600/`, `looser-1600/`). Each folder holds `before-<change>.png` (today's ticket page) and one `<option letter>-<change>.png` per option. Unique basenames. 1600 light; 800 dark only where narrow changes the layout.
- Write a draft report at the report path first (options, changes, findings, no Image: lines).
- Send `[docket-n0r.7 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.7 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.7-ticket-rules-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
