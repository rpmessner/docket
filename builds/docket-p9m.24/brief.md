# Brief: docket-p9m.24

## This build
- Ticket: docket-p9m.24
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.24-sendback-reason on design/docket-p9m.24-sendback-reason
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.24-sendback-reason
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-p9m.24/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-p9m.24. Draw pictures of a pull request card's Send back with an optional typed reason, and of the receipt saying who sent it back and why: the owner with the reason they typed, or the automatic check with the rule it hit. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-p9m.24` in `~/dev/utils/docket`.
- docket-p9m.23 (built and accepted, publishing): the receipt on the Requirements row. Read `builds/docket-p9m.23/report-r3.md`, `builds/docket-p9m.23/pr.md` and its evidence. Its picked mockups (`docket question show docket-q-e1c65acdc7af0807 --json`, "Requirements row") show "Sent back automatically" and "Sent back by Alex" plus a reason. Your options extend that receipt; don't move it.
- `crates/docket-core/src/pull/sent_back.rs` (the `Record` today: timestamp, blockers, recipient) and the window's Send back action (`crates/docket-window/src/pulls/send_back.rs`, `pulls/view/actions.rs`). p9m.23's branch is `fix/docket-p9m.23-sendback`: read it, don't merge it.


## Tickets
docket-p9m.24

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the reason field and the receipt wording.
- `verify-before-claiming`.


## Decisions already made
- Send back stays one decision. The reason is optional and never blocks sending. One button does one thing; no tab bars.
- Show at least two clearly different options for where the reason is entered. For example: an inline field that opens under Send back with Send and Cancel, versus a one-line field always shown beside Send back.
- States, with made-up data:
  - the card before sending, with the reason entry open;
  - the receipt for an owner send-back with a reason;
  - an owner send-back without a reason;
  - an automatic send-back naming its rule;
  - an old record (today's "Sent back" with the time).

  At 1198 dark and 658 light, plus `before.png` per state (p9m.23's receipt where it applies).
- Crop every picture tightly to the card, so the options differ at a glance. At most 16 pictures in total.
- Native window captures in a private headless Sway, with made-up data, never the owner's window. Pictures go in `.pi/design/docket-p9m.24/<state>/<option>.png`. Send me the folder; I publish them. Don't push.
- In the report, propose the record format change: optional sender, reason and automatic fields. Say whether older docket binaries read new records unchanged (unknown fields ignored) or the format needs a version, and how another machine's docket reads it.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main` (f8e36412). The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings:
  - docket-c9s.3 (Work approvals context).
  - docket-1ph.12 (Go approval pictures).
  - docket-nwi.46, docket-nwi.44 (slots and holds).
  - docket-ys4 (epic park recapture).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-p9m.24/<state-slug>/<option-slug>.png`, every picture a distinct file. Send `[docket-p9m.24 images] <folder>` with one line per picture saying what differs.
- Once I return the pinned commit, write the report: what each option does in one sentence, the record format proposal, your `ux-critique` findings, your recommendation, and one `Image:` line per picture.
- Report sent as `[docket-p9m.24 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.24 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.24-sendback-reason. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
