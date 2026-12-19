# docket-u0h report (round 3): complete

Branch feat/docket-u0h-results-tab (worktree ~/dev/utils/resultstab), base and integration tip 5cf1ebd3. Not pushed, no PR. Final HEAD **0c45f6a2fb2ecfbeae3fc61cc1f020b35ed9f110**.

## What changed

Spec as you approved it: no new ticket status or kind, research = the `wayfinder:research` label, `discovered_from` is the follow-up link, no `cites` in ticket files, drafts under the git common dir, Accept notice through docket's notice route.

**Core (`docket-core`)**
- `question::review`: a `docket_fsm::machine!` for where research stands (Building, Waiting, Revising, Accepted; Report, Accept, SendBack, Withdraw, Reopen; all 20 pairs declared). Effects as data: CloseTicket and NotifyCoordinator on Accept, DeliverComments on Send back. The stage is folded from the ticket's review questions; inconsistent records fail closed (Waiting).
- New question kind `review` and answer `Action::Review(Verdict { decision: accept | send_back, next: file | discuss | park, comments: [{note, section, text}] })`. Owner-only: agents may only add notes; a non-owner Withdraw of a review is refused too. Review entries record `by: owner` and replay with it (like design), so a hand-written agent verdict fails to decode. Send back needs a comment on a reported note; Write is refused on reviews; Accept needs every reported note readable in the main checkout (checked in `prepare`, so remote answers are covered too).
- Gates, checked under the same `.foreman-write-lock` the write takes:
  - In `Repository::write` and `file_request`, research must be open and not yet accepted for these to be refused: a new or changed `discovered_from` naming it; starting (`update --status in_progress`) a ticket drawn from it (descendant or `discovered_from`); closing it before Accept.
  - In `Questions::insert`, any non-review question on a ticket whose results are under review (Waiting or Revising) is refused, and only `report` can create a review. Questions before the first report stay allowed, because coordinators relay research builds' questions mid-build.
  - Inside the ticket write, questions are read via `Questions::with_prefix`, never `Questions::open`. Its `Repository::load` waits on the common-store flock the write holds; I hit that deadlock and fixed it.
- `Drafts` (`<git common dir>/docket/review/<question>.json`, atomic temp-file writes). `review` is added to the store-path inventory, so `docket guard paths` lists `docket/review`. The pinned guard test is updated (see Risk).
- `Wake::ResultsAccepted { ticket, question, next }`, validated before any paste: "[docket] harbour-7: the owner accepted the results · file tickets. Follow-up work may start; proposals cite note sections. Run: docket question show <id>".

**CLI**
- `docket review report <id> --note PATH [--note …] [--title] [--ask]`: refused for non-research, closed, already-waiting or already-accepted tickets, and for note paths that escape the checkout.
- `docket doc path brief|plan <id>` is refused for work drawn from held research. Briefs also launch design rounds, so this covers them.
- Refusals exit 2 and write nothing. Wording follows `cli-refusal.txt`; the first line names the state (waiting, sent back, not accepted yet).
- The first slice's unlocked CLI pre-checks are removed; core owns the checks.

**Window**
- New Results tab in Decisions, after Questions, shown while a review waits or was just finished. It follows the Inbox and Answered pattern as a view of Questions, so the navigation machine is unchanged. Its own interaction is a `docket_fsm::machine!` (Reading, Composing, Choosing, Finished; 28 pairs).
- The pane: header (pill, ticket, Research, build and time, title, status line naming waiting children, note tabs with line counts or "can't read"). The header pins to one line once the note scrolls. The note reads in place through the reader's prose, with Comment on each section, a composer, and Edit/Remove on saved comments.
- Footer: Send back with N comments, split Accept whose chevron offers file tickets, discuss or park, and receipts after finishing. An unreadable note shows the error box, disables Accept with its reason, and Send back carries a whole-note comment.
- Board: research awaiting review moves to Blocked with "results to review"; sent back, it shows "revising after your comments". Reviews stay out of Questions and Answered counts and lists.
- Effects after publish: Accept closes the ticket ("Results accepted · file tickets") and sends the Wake on the ticket's coordinator route (best-effort, like Unparked). Send back reuses the existing answer delivery to the build terminal, with the receipt reading delivered or not delivered.

## Commits
- 8fc6f3b2 review question kind guards follow-up work (round 2)
- 4a87df9f research review gate, review report and owner verdicts
- 4d86ddd7 Accept notice on the coordinator route; lint floor fixes
- aa7d2d54 Results tab in Decisions
- 4b4b60a4 Results tab at the window seam, and captures
- 0c45f6a2 comment count label of its own

## Evidence
- **Final gate (locked, from the main checkout):** `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-u0h --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate docket-u0h: ok`, `gates feat/docket-u0h-results-tab: ok`. gates.json records tip 0c45f6a2…, exit 0, 2026-12-19T12:41:12Z. That is the only listed gate for the paths I touched (all Rust crates), and it is recorded at the final HEAD with the same script (`~/dev/utils/skills/skills/dispatch/scripts/closeout.py` resolves to the same file).
- **verify-merge:** `python3 -B -m unittest discover -s .agents/skills/verify-merge` → 3 OK. `verify-merge.py` with both policies → exit 0; Python, shell and Pi switched; linked model 10080 states, 0 mismatches; 51 receipt cases, 0 mismatches; 441 file sets and 137 command checks, 0 discrepancies. The approval closure (`question/tests/approval.rs`) now explores the review kind and four review actions against an independent expected table.
- **Tests added:**
  - Core: `question::review::tests`, 11 tests (machine table, fold, fail-closed, owner-only, signed replay, readable notes, drafts).
  - CLI `tests/review.rs`, 7 end-to-end tests: report; follow-up waits for Accept and only for research; questions wait only under review; children wait (doc path brief/plan, start); close only through Accept; the build reads send-back comments; agents can't finish a review.
  - Window: `results::tests` (4) and `input_tests::results`, 5 click-driven seam tests checked against the records, plus the capture.
- **Captures:** seven before/after pairs in `builds/docket-u0h/evidence/` and `manifest.json`. Captured: 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427 0c45f6a2fb2ecfbeae3fc61cc1f020b35ed9f110. I compared each after-capture against the approved picture of the same name: layout, copy and states match. The only differences are data: Backlog (3) from the seeded children, and times.

## ux-critique (after-captures against the approved pictures)
I read the affordance and colour lenses in full. Hierarchy, composition, typography, density and the heuristic evaluation were applied from their definitions, not re-read in full, to save context. Brand consistency is skipped: there is no mood.md, voice.md or tokens.md.

Fixed:
1. Composition, severity 2: the composer wrapped the editor's own bordered well in a second bordered box. It now uses the editor's well, as the question card does.
2. Consistency, severity 2: an accepted review leaked into "Answered (1)". Finished reviews now stay in Results.
3. Copy, severity 1: the section comment count came from a string hack. It now has its own label.

Open (pictures approved, so not changed without you):
1. Discoverability, severity 2: Results is not counted in the project badge or the Decisions total. This matches the approved pictures (harbour 3, Decisions 3).
2. Colour, severity 2: a review waiting on the owner is in the red Blocked lane. You deferred this (Q4).
3. Efficiency, severity 1: the composer has no Esc or Cmd-Enter; Save and Cancel need the mouse.
4. Status, severity 1: while delivery of a send-back is pending, the receipt shows only the chip, with no detail line.

## Review findings (code-review against 5cf1ebd3)
**Standards.** Fixed: the lint floor (map_or_default, no `Result::ok`, atomic writer, typed JSON in tests); two functions over 100 lines split; the strip click routing moved into a helper (`pick_decision_tab`); the comment label hack. Open: none.

**Spec.**
- Every brief item is covered: children wait (doc path, start), the research label and close-through-review, report, owner-only verdicts, drafts, the notice route, the Results tab, tests, captures, ux-critique and the locked gate.
- Judgment calls inside the approved spec:
  - Questions are gated from the first report, not from creation (see Core).
  - "Leaves alone existing work-project tickets": no ticket in the local repos is labelled `wayfinder:research` and open (I scanned ~/dev; the hits were body text). Closed research is never held, so existing queues aren't affected. An open labelled research ticket elsewhere would now hold its children until reviewed, which is the new process.
  - Send back with an unreadable note and no comments sends one whole-note comment per unreadable note, so the "send back carries comments" rule holds.
- Open: none.

**Risk.**
1. Wire format (Merge danger): question files gain `"kind": "review"` and `{"review": {…}}` answers. Docket binaries from before this change, including windows on other machines, refuse these files, and `question ls` fails for the whole repo once a review exists. Ship the update before the first `review report`.
2. Guard inventory: `docket guard paths --json` now lists `docket/review` under `git_common`. Per docs/guard-facts.md, a pinned-inventory change needs a guard review. The external guards (claude-hooks, house-guard) protect the path from the inventory, but their review is not done.
3. Concurrency: the gates run inside the write lock of the checkout they write. `docket new` run in a build worktree takes that worktree's lock, not the main checkout's, so it can still race a review write. That is outside the house convention, since tickets are filed in the main checkout.
4. The Accept notice is best-effort and not queued for retry. The durable record is the accepted question.

## Unverified
- No real Herdr delivery. The sent-back capture marks delivery as delivered through a test-only setter, and the accepted capture names coordinator t2j6 the same way. The live routes are the existing answer delivery and the `Wake` route.
- Holds (`docket hold`) are not gated for work drawn from held research; briefs and starts are.

## Discovered work (for you to file)
1. A guard review of the `docket/review` inventory entry in claude-hooks and house-guard.
2. Count Results in the project badge and the Decisions total. This needs a picture change.
3. Esc and Cmd-Enter in the review composer.
4. Optionally gate `docket hold` for drawn work.
5. Optionally mention `docket review report` in docket's own `docket --skill` text (repo `crates/docket-cli/src/skill.txt`).

## Skills list (for the skills coordinator; skills repo not edited)
- dispatch research close-out: instead of closing a `wayfinder:research` ticket, run `docket review report <id> --note <path>…` and stop. `docket close` on research is refused until the owner accepts.
- After a send-back, the build reads the comments with `docket question show <id>`; each names its note and section.
- After Accept, the coordinator gets "[docket] <id>: the owner accepted the results · <next>". Proposals cite note sections (`note#section`) in the ticket body or the note, not in ticket fields. Follow-up tickets use `--discovered-from <research id>`.
- There is no `derived_from` or `cites` key; follow-up links use `discovered_from`.

## Try it
Native window, no devserve or walkthrough (item 10 skipped per the brief). To try it yourself in a scratch repo:
1. Label a ticket `wayfinder:research`, put a note under `notes/research/`, and run `docket review report <id> --note notes/research/<note>.md`.
2. Open `docket ui`: Results (1) appears beside Questions.
3. Comment on a section, then use Send back or Accept's chevron.
4. Before Accept, `docket new … --discovered-from <id>` and `docket doc path brief <id>.1` exit 2.

No scratch windows or terminals were started.
