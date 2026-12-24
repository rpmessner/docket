# Brief: docket-ys4

## This build
- Ticket: docket-ys4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-ys4-park-epic on design/docket-ys4-park-epic
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-ys4-park-epic
- Base: ebdd0daba673438d93aeee15b92ad090c3724963
- Report: ~/dev/utils/docket/builds/docket-ys4/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-ys4, which the owner calls urgent: pictures of how he parks a whole epic from the window (the epic and the work under it go to Backlog, with Undo) and brings it back, without typing a ticket number or opening a terminal, so he can pick before anything is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-ys4` in `~/dev/utils/docket`, including its note with the owner's words.
- What parking does today on disk: the triage park command and its cascade to children that inherit approval (`docket triage --help`, its code and tests). The pictures show that existing behaviour; they do not change it.
- Where an epic shows in the window today: the epic row and "Epic map" on the Board, the lane board an epic opens into, the Backlog tab, and List, Graph and Timeline. The owner's report of the gap: "i'm on the board, I click on an epic it takes me to a akn-ban style board and when i click on any ticket it shows me just htat ticket".
- The existing ticket-level "Move to Backlog" and its Undo: reuse their wording, placement conventions and Undo pattern.


## Tickets
docket-ys4

## Skills
- `design-pack` for the named options; `prototype` on this throwaway branch; `ux-critique` on each option; `ui-patterns` for the confirmation and Undo wording; `ux-laws` for where the action sits.
- `verify-before-claiming`.


## Decisions already made
- The epic is one unit: one action parks it and every ticket under it that inherits its approval. Tickets under it that the owner approved separately stay approved; the confirmation says how many go and how many stay.
- Undo right after, and a matching bring-back from the Backlog tab.
- He must never need a ticket number or a terminal.
- Show at least three clearly different options for where the action lives and how it confirms (for example: on the epic row of the Board; in the header of the epic's own board; a menu on the epic wherever it shows), each on the same made-up fixture: one epic with eight tickets, two building, one separately approved, the rest waiting; plus a second epic left alone.
- For each option, these states at 1198 dark and 658 light: the action where it sits; the confirmation with its counts; right after, with Undo; the epic in the Backlog tab with its bring-back. Also one `before.png` per state (today's window on the same fixture).
- The owner needs this soon. In the report, say which smallest slice could ship first and still let him park an epic from the window (for example the action and Undo on the Board first, the Backlog bring-back second), and draw the options so that slice is visible on its own.
- Crop every picture tightly to the part that changes, so the options look different at a glance; the owner answered an earlier question today with "I don't see any differences", and has rejected pictures that showed the right-hand panel's tab bars. Keep that panel out of frame. The question takes 16 pictures in total, so also make one labelled montage per option (states left to right, 1198 dark above 658 light) that I can use.
- Native window captures in private headless Sway, made-up data, never the owner's window. Pictures go in `.pi/design/docket-ys4/<state>/<option>.png`. Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype of the action, confirmation, Undo and bring-back; no tests required, nothing kept. What parking writes on disk does not change.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (ebdd0dab). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Open pull requests that change nearby screens, for awareness only (do not merge them): #502 adds a "Coordinator handoff" shelf below the Board's lanes and changes the Stalled lane; #498 changes the right-hand Review desk.
- Running siblings: docket-xg4.46 (Pictures list), docket-nwi.39 (hold kinds, CLI only).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-ys4/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-ys4 images] <folder>`, then write the report with what each option does in one sentence, the smallest slice that could ship first, your `ux-critique` findings and recommendation, and an `Image:` line per picture.
- Report sent as `[docket-ys4 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-ys4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-ys4-park-epic. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
