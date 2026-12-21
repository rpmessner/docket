# Brief: docket-1ph.9

## This build
- Ticket: docket-1ph.9
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-1ph.9-desk-sidebar on design/docket-1ph.9-desk-sidebar
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.9-desk-sidebar
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-1ph.9/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-1ph.9: pictures, at the widths the owner really uses, of how the right-hand Review desk should work as a sidebar, so he can pick before anything is built. The merged desk (pull request 494) was designed and checked at full width; in use it is a sidebar, its side-by-side queue and reader don't fit, and its header is a tab bar the owner has rejected three times today. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-1ph.9` in `~/dev/utils/docket`, every note: they are the owner's words and they are the brief.
- The merged desk: `crates/docket-window/src/view/needs_you/` (start at `chrome.rs`, `review_desk_header`) on `origin/feat/docket-dnc.37.3-split-desk`. Your branch starts at `main`, which does not have the desk yet: first run `git merge origin/feat/docket-dnc.37.3-split-desk` in your worktree (cached ref, tip 87e8c8a9; a trial merge had no conflicts). The mockups build on that.
- The approved 1ph.8 mockups for what the owner thought he was getting: `docket question show docket-q-9509c50471fee74b --json` and the `docket-1ph.8/*/review-desk.png` pictures on pr-assets.


## Tickets
docket-1ph.9

## Skills
- `design-pack` for the named options and pictures; `prototype` on this throwaway branch; `ux-critique` on every option before handing it over, and `ux-laws` where sizing or grouping is argued.
- `verify-before-claiming`.


## Decisions already made
- The owner's direction, in order of weight:
  1. "we dont need a tab bar with one tab, much less a secondary tab bar w/ two" and "I hate the tabs, we don't need two tab bars for three tabs". Today the shell has Tickets | Decisions, and under it the desk has Review desk | Results (Results appears when research results wait). No option may show two stacked tab bars.
  2. Don't revert: go forward from the merged desk.
  3. The desk's bar either does a real job in fixing the sidebar layout or it goes. One way it could earn its place: at sidebar width its tabs switch between the queue and the open item (for example "Questions · 5" and the open item's title), replacing the back button and the side-by-side split that doesn't fit. If no option like that holds up, remove the bar and draw the plain "Review desk" heading from the 1ph.8 mockup.
  4. One option could be the queue in the sidebar with the open item in the main area.
- Measure first: the right pane's real width at the default divider position at window widths 1198, 1440 and 1758, and the narrow single-pane layout at 658. Put the numbers in the report. Every option is drawn at those real pane widths, not at a full-width desk.
- Show at least four clearly different options, not variations of one: (a) the bar as queue | open item tabs; (b) no bar, plain heading, queue then item in one column with a way back; (c) queue in the sidebar, item in the main area; (d) one of your own. Each option must answer: where Results lives without a secondary tab bar, where the queue selector and History go, how you get back from an open item, and where the total and unread counts show.
- Pictures are native window captures with a realistic amount of made-up work (a dozen items across questions, steps, pull requests, approvals, and one waiting research result), never the owner's window or real data. For each option: the queue, an open question, an open pull request, and the Results state, at the 1198 sidebar width in dark and at 658 in light. That is 8 pictures an option; the question takes 16 in total, so also make one montage per option (`montage ... -tile 4x2`) that I can use if the set is too big.
- Pictures go in `.pi/design/docket-1ph.9/<state>/<option>.png` plus `before.png` per state (the merged desk as it is). Send me the folder; I publish them. Don't push.


## Scope and boundaries
- A throwaway prototype in `crates/docket-window/src/view/needs_you/` and whatever it needs to render the options; no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Two builds are parked behind this ticket (docket-2tn, docket-xg4.35): their pictures were rejected only because the desk's tab bars were in them. Nothing for you to do about them; it is why this round matters.
- Running siblings touch the footer (docket-c9s.2, docket-xg4.29), macOS menus, Herdr reads and the document reader; none touches the desk.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as `.pi/design/docket-1ph.9/<state-slug>/<option-slug>.png` (every picture a distinct file), send `[docket-1ph.9 images] <folder>`, then write the report with the measured widths, the options, what each answers on the four points above, your `ux-critique` findings and recommendation, and one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-1ph.9 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.9-desk-sidebar. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
