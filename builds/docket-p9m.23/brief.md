# Brief: docket-p9m.23

## This build
- Ticket: docket-p9m.23
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-p9m.23-sendback on proto/docket-p9m.23-sendback
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.23-sendback
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-p9m.23/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-p9m.23: pictures of a pull request card that already has a send-back at its current head, showing who sent it back, why and when, and not offering Send back again; plus a card whose Approve is disabled saying why beside the button. The owner picks before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-p9m.23` in `~/dev/utils/docket`, including the coordinator note: the real case was an automatic send-back (a design picture over the 8192 px limit) delivered eight minutes before the owner pressed Send back; the card did not show it, and both presses failed with "Request not saved. Send-back changed. Refresh pull requests.".
- `crates/docket-core/src/pull/sent_back.rs` (`Attempt::publish`, `Delivery::Sent`) and the Pull requests card code in `crates/docket-window/src/pulls/` on `main` (it now has the Fitted header, the project type label, requirement chips and the Pictures list).
- The card's existing wording and button conventions; reuse them.


## Tickets
docket-p9m.23

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the wording of the existing send-back and the disabled-Approve reason.
- `verify-before-claiming`.


## Decisions already made
- At a head that already has a delivered send-back, the card shows it (who: owner or automatic; the reason; when) and does not offer Send back at that head. Approve stays disabled while that send-back stands, and the card says so beside the button.
- When the head changes, the card returns to normal.
- Show at least two clearly different options for where the existing send-back sits on the card (for example: a line in the requirements area where the chips are; a banner at the top of the card body), on the same made-up fixture: one card with an automatic send-back for an oversized picture, one with an owner send-back with his typed reason, one ordinary card for comparison.
- States at 1198 dark and 658 light, plus `before.png` per state (today's card on the same fixture).
- Crop every picture tightly to the card, so options look different at a glance; keep the right-hand Review desk and tab bars out of frame. At most 16 pictures in total.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-p9m.23/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype; no tests required, nothing kept. What docket stores for a send-back does not change.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings in the same folder: docket-xg4.35 (pull request card header and Copy icon, finishing). Others: docket-ys4, docket-2tn, docket-nwi.34 (lapsed grants design round), docket-nwi.37, docket-nwi.38, docket-p9m.19.8.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-p9m.23/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-p9m.23 images] <folder>` with one line per picture saying what differs, then write the report with what each option does in one sentence, your `ux-critique` findings and recommendation, and which of the two failure cases (stale record or already delivered) the fixtures reproduce.
- Report sent as `[docket-p9m.23 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.23 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.23-sendback. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
