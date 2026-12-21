# Brief: docket-xg4.44

## This build
- Ticket: docket-xg4.44
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.44-stalled-meaning on design/docket-xg4.44-stalled-meaning
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.44-stalled-meaning
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-xg4.44/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-xg4.44: pictures of what "Stalled" should mean on the Board, the List and the footer chip, so the owner can pick before anything is built. Today a claimed ticket whose build ended its turn and waits for the coordinator to review or publish counts as Stalled; the owner saw "19 stalled" when almost nothing was stuck. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-xg4.44` and `docket show docket-xg4.37.2` in `~/dev/utils/docket`: the owner's words are in the notes of the second.
- The shared display-state rule for Stalled and its users: the Board lanes, the List state filter, the footer chip (`Shell::stalled` counts Work approvals problems, which is a different set from the List's Stalled state; the footer build docket-xg4.29 found that today the chip's number and the Stalled filter can disagree).
- `docs/specs/` for the status vocabulary spec (docket-xg4.24) that defined Stalled.
- docket-xg4.41 (List marks a claimed ticket with an unreadable hold or question differently from the Board): settle it in the same rule. Its earlier pictures are on pr-assets at 4f448a5a under `docket-xg4.41/`.
- Your branch starts at `main`, which lacks today's merges. First run `git merge origin/feat/docket-dnc.37.3-split-desk` (cached ref, tip 87e8c8a9; no conflicts in a trial) so the mockups show the current window.


## Tickets
docket-xg4.44

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the words a state shows.
- `verify-before-claiming`.


## Decisions already made
- The owner's direction: "I feel like stalled should be a status for sessions that have otherwise escaped the usual process and need attention of some kind, like a ! herdr agent window maybe other situations too". Stalled means a session that fell out of the normal process and needs someone to look: a Herdr agent terminal showing its attention mark, a usage limit, a hung gate, a claimed ticket with nothing running. A build that ended its turn and is queued for review or publish is inside the normal process and must not count.
- One rule for all three places: the chip's number, the Board's Stalled lane and the List's Stalled filter always show the same tickets.
- Open for the pictures to answer: where a build that finished its turn and waits for review or publish shows instead, and what it is called (for example its own "Waiting for review" state, or staying in Building with a mark); and how a claimed ticket with an unreadable hold or question shows (docket-xg4.41).
- Show at least three clearly different options, each on the same made-up fixture: about a dozen claimed tickets of which two have truly escaped (one attention mark, one claim with nothing running), one hit a usage limit, one has a hung gate, six ended their turn and wait for review or publish, and two are building normally. Under today's rule the chip would say 10; say what each option's chip says.
- For each option: the Board, the List filtered to Stalled, and the footer chip, at 1198 dark and 658 light. Crop to the part that changes; the owner has rejected pictures today for showing the right-hand panel's two tab bars, so keep that panel out of frame. Also one `before.png` per state (today's rule on the same fixture). The question takes 16 pictures in total, so also make one montage per option that I can use.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-xg4.44/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype of the display-state rule and its three views; no tests required, nothing kept. How builds, stages and holds are recorded does not change.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Related and waiting on this round: docket-xg4.37.2 (pull request 479, the chip's count, held), docket-xg4.41 (held), docket-xg4.29 (footer labels, building now; it wires the chip to the existing Stalled filter and leaves the count alone).
- Running siblings: Review desk design round (docket-1ph.9), footer (docket-xg4.29), pull request cards (docket-sux), Change list validator (docket-xg4.46), macOS menus, Herdr reads, document reader.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-xg4.44/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-xg4.44 images] <folder>`, then write the report with the rule each option states in one sentence, what its chip says on the fixture, where review-queued builds show, your `ux-critique` findings and recommendation, and one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-xg4.44 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.44 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.44-stalled-meaning. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
