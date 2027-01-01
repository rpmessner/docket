# Design approval (docket-86l)

Show the owner the proposed change before dispatch and the actual change before Approve.
Go authorizes work. A **design approval** accepts a specific proposal for one ticket.
[Approve](pull-approval.md) accepts one pull request head. None implies either of the others.

Pull request 158 showed badge captures. Its Summary included a colour rule, but only
"Not verified" named the warnings and errors losing colour across the window.
Under this spec a badge proposal cannot cover that sweep. Show the affected screens,
including failing pulls and recommendations, or leave those changes out.

## Which tickets count

**Marked tickets only** (owner, docket-q-2c85ae0b49d79ae0). Use the exact ticket
label `design`. The filer marks each build ticket when proposing a change to what
someone sees, including colour, layout and copy. Labels do not flow down from epics.
The coordinator checks scope before dispatch and again before publishing. If the
coordinator or builder discovers a visible change, stop. The coordinator adds the
label in the main checkout, preserving other labels, and gets a design answer before
work resumes. Never remove the label to bypass review.

For an unmarked fix, put `None: nothing a user sees changes` under `## Design` in
the brief. Check that claim against the actual diff at closeout. For example, compare
base and head renders of the affected states if unsure. No mandatory pixel test,
path check or capture requirement for unmarked work. A marked ticket cannot use
`None`. If scope shrinks to invisible work, rescope it with the coordinator first.

Accepted risk: an unmarked change to the look can slip through both Docket checks,
even a sweep through every drawing file. The checks catch missing evidence for
marked work. They cannot detect an omitted label or prove a screenshot covers a diff.

## Proposal and answer

**Rollout (slice 1):** Upgrade the CLI, window and other strict readers before
creating the first `design` record. Older binaries reject `question ls` for the
whole clone on an unknown kind, including reads by the merge guard. The record
and CLI are available first; image review, dispatch and pull checks come later.

Use the ticket question in the clone's shared store ([decision 42](docket.md)). Keep
its history, lock and atomic publication. No tracked answer, separate approval file,
new Go mark or merge permission. A step marked Done, agent critique, free-text "yes",
notification or successful wait cannot authorize design work.

**A pick is enough** (owner, docket-q-2480f20d3e3b24cc). Use `kind: design` on a
ticket only. Never set `pull` or use a pull URL as design evidence. Show one or
more complete options. Even one proposal has a named option to pick. No second
Accept. Only the picked option's images define the approved design.

Use existing `options` strings as unique keys. Add `design_options`, mapping each
key to its named changes and their ordered image URLs, for example
`{"Keep colour":{"badge":["URL1"],"warning-colours":["URL2"]},"Neither":{}}`.
An empty map explicitly means no design, such as "Neither, I will say what I want".
Require at least one pictured option. List each change in the ask. Each declared
change needs at least one picture. The ordinary `evidence` list contains the same
URLs in option and change presentation order. Reject ambiguous mappings.

Under the question lock, compare the proposal the owner saw with the current one.
On mismatch refresh without answering. On success append the existing single-choice
`pick` with `by:"owner"`, `at` and a `proposal` fingerprint. Use SHA-256 of the
canonical JSON (RFC 8785) of question ID, ticket, title, ask, ordered options,
recommendation, design mapping and evidence. The object keys are `id`, `ticket`,
`title`, `ask`, `options`, `recommendation` (null if absent), `design_options`
and `evidence`. As with Go, the role is a local
assertion, not authentication. Require replay to agree with the final entry,
answer and timestamp. Never infer the role from old history. A text answer,
empty option, multi-pick, generic choice or confirm cannot pass.

Changed scope, options or pictures require a new question. Adding requested
context may return a question to Open but cannot replace its proposal. For design
questions allow only supplemental non-image references in that transition. Bind
the full evidence list at answer time and replay each answer against its own
revision. Never edit an answered proposal in place.

A replacement question names the current design question in `supersedes`
(`question new --kind design --supersedes QUESTION ...`). Under
the store lock allow one first proposal per ticket and only a successor to the
current one. Withdraw an unanswered proposal before replacing it. Retain answered
ones as history. Only the tail counts, even if withdrawn. Reject forks, gaps and
cross-ticket links. Keep superseded questions read-only, including on reopen. Do not choose by file time. A new proposal blocks immediately.

**Image storage** (coordinator decision, existing practice). Publish to the repo's
`pr-assets` branch. Use one immutable URL per image:
`https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true`.
Require the same repo, 40 lowercase hex digits and a safe relative path. Use only
made-up data for public repos. Apply the same rules to pull captures. A later slice
must settle private or watch-only repos without such a branch. Never upload to a
public fallback or accept a moving branch, local path or page in place of images.

Show `Design for TICKET` and the proposed changes grouped by option on the question card. Put the
image count and the docket-1ob slideshow entry on the resting card. In the open
card show proposal previews with change names in evidence order. Click to enlarge
in the same viewer. Keep its size, decode and count limits. Reject excess images
rather than dropping them. Show `Loading proposal` or `Cannot load FILE. Retry`
in place of a missing preview. Disable a design pick until its images load.
The owner can still ask for evidence, set aside or write a refusal. Reuse the
previews in Answered. A stale image response cannot enable a different proposal.

Agents can prepare mockups, ask, supply requested evidence and withdraw unanswered
questions. Only the owner can answer or reopen. Never pass an owner flag, drive an
owner action or write a record on the owner's behalf. If the build discovers a visible
change outside the proposal, stop and send it back to the coordinator for review.

## Dispatch

Pickup is a view. Derive it again on every read, including immediately before launch.
A direct or inherited Go never substitutes for the ticket's own answer. Keep the usual
Backlog, dependency, parent, live build and Go filters. Do not cancel a running build
or release an unrelated hold when an answer changes.

Apply this table to a design ticket. From **any** previous state, take the first
matching observation on refresh. Only the last row lets ordinary pickup continue.

| Observation | Design state | Effect |
| --- | --- | --- |
| Cannot read or validate records | Unknown | Report the error. Do not dispatch from cached data. |
| No proposal, or current question withdrawn | Missing | Coordinator must present a proposal. |
| Owner requested evidence | Incomplete | Asker supplies it. Adding evidence returns to Open. |
| Open, reopened or set aside | Pending | Wait for the owner. Reopening clears permission immediately. |
| Written answer or option without a design | Not approved | Stop. Revise or drop the change. |
| Owner picked a pictured option on the current proposal | Approved | Reapply normal pickup, including other asks, holds and capacity. |

Plain `docket ready` leaves blocked designs out of its ready list. In terminal
output list otherwise eligible omissions separately as `Not ready: ID needs design
approval (reason)`. Keep plain JSON a list of ready tickets only. For an otherwise
eligible Go ticket, `docket ready --go --json` retains the row with, for example,
`"pickup":"needs_design","why":"pending"`. Use `missing`, `incomplete`, `pending`
or `not_approved` for the four readable waits above. A read error fails the command.
Report `pulls_checked` as decision 33a does. This extends [decisions 33a and 39](docket.md): preserve
build and hold precedence, then check design before generic open asks, `in_review` and slot waits.
Show `Needs design approval` with the reason in Work approvals. Count the wait in
`capacity.excluded.needs_design` when exclusions are known. Do not change slot reasons.

Never admit a blocked design to `--unclaimed`, `capacity.next` or a ready wake,
including catch-up. Rank slots after excluding it. When the last wait clears,
use the normal two-read wake rule. The CLI need not fetch an image to compute pickup.

## Pull request review

**Publisher and closeout requirements.** For a marked pull, require the publisher
to list every build ID on a `Tickets:` line
in Summary. Check each against the main checkout. Also check exact ticket IDs in the
head branch so deleting the line cannot hide a marked branch. Do not use a single
best-effort ticket hint, incidental prose references or changed files. If neither
source identifies the work, Docket cannot infer a missing association. Closeout
knows the brief and must refuse an omitted marked ID. Leave watch-only repos alone.

For each marked ticket, require `Design: TICKET QUESTION PROPOSAL OPTION` under
`## Summary` (option is the rest of the line). Check the same current approval used
for dispatch, including the fingerprint and selected option. For each change name
in that option require:

- A `Visual change: TICKET/NAME: description` line in Summary. Name the visible
  scope in the title too. A line under `Not verified` does not count.
- A matching `TICKET/NAME` row in a `Change | Before | After` table under
  `## Evidence`. Both cells must embed readable images of the base and reviewed
  build, even for new UI (show the previous screen). Use the same data, theme and
  width on both sides. Repeat rows for additional states and widths. Record
  `Captured: BASE HEAD` with full comparison commit IDs in Evidence.

Parse rendered Markdown, excluding examples, comments and quoted text. Flag
ambiguous or duplicate declarations, bare links, missing pairs, reused proposal
links and mismatched revisions. Keep evidence in the pull body, not a commit that
would move its own head. The publisher checks the final diff and image content.
Docket checks structure, identity and availability, not the truth of the prose.

Show the result on the resting card next to the action, before the first click.
The checklist is advisory for Approve; the publisher still supplies the evidence
above. Keep failing checks and merge conflicts as blockers. Displaying the checklist
never records a decision or notifies a build.

| Observation | Card | Approve |
| --- | --- | --- |
| No marked ticket | Unchanged | Existing rules |
| Checking pictures | `Checking design evidence` | Existing rules |
| Review data cannot be read or the pull does not match origin | Cannot check design | Unavailable |
| Picture failures | List each picture and side with the reason and any applicable limit. Red cross: the coordinator must replace it. Amber arrows: download failed, Retry that picture. Blue spinner: retrying, Retry disabled. Setup problems have no picture retry. | Existing rules |
| Any missing or stale item | `Not ready: ...` listing ticket and gaps, e.g. `warning-colours: missing After` | Existing rules |
| All marked tickets pass | `Design evidence ready` with access to captures | Existing rules |

Local cards and All projects rows count changes and pictures when ready. Show changes
opens the checklist for that pull; the choice survives list refresh. When evidence
has gaps, show the reasons first, then the affected changes with their full
descriptions. Count affected changes once each. Keep passed changes behind a counted
disclosure. Align Visual, Before and After under one set of headings. A green check
means passed and an amber square means missing. Picture problems use the same
signs as their reasons above the grid.

Recheck the open pull, base, head, body, ticket marks and answers before writing
any receipt, including via non-pointer actions. On change reset confirmation and
recompute. Discard late results for old inputs. Picture availability does not gate
writing a receipt. After a push, the publisher retakes captures and the new head
needs its own merge approval, not a new design answer unless the proposal changed.

## Acceptance checks

- In a scratch clone, mark an epic Go. Its design child waits while an ordinary
  sibling can take the last slot. Pick a pictured option in a linked worktree and
  check both queues. Reopen it between observing capacity and starting the build:
  the launcher must stop. Corrupt history must never restore permission.
- Replay the badge example with synthetic data. Check that Approve records the
  displayed head while the checklist still shows what is missing. Replace the body
  without pushing, then push a new head. Neither a cached result nor a previous
  approval receipt may stand in for a fresh check.
- Capture the question and pull cards at 658 and 1198 logical pixels, including a
  failed image. Use the existing pull slideshow and the resting-card entry from
  docket-1ob. Verify that viewing images neither answers nor approves anything.

## Contract for the launcher

In the main checkout, run `docket show TICKET --json` and check `id` and `labels` (an array of strings).
For `design`, require `TICKET QUESTION PROPOSAL OPTION` under `## Design` in the
brief, one line per marked ticket. For wholly unmarked work use `None: nothing a user sees changes`. Stop on
a visible change not covered by the brief. Have the coordinator mark and re-ask.

Create a ticket question with `--kind design`, named options and `--design-options`
JSON mapping option strings to change names to arrays of image URLs. Attach each
image with `--evidence URL` in display order. Use same-repo `pr-assets` images at
`https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true`.
Only an owner pick of one pictured option counts. No separate Accept.

Immediately before launch and publication run `docket question show QUESTION --json`.
Require exit zero. The CLI test `tests::design::launcher::launcher_contract`
(`crates/docket-cli/tests/tests/design/launcher.rs`) pins these fields:

| Field | Required for approval |
| --- | --- |
| `id`, `ticket` | Strings matching QUESTION and TICKET respectively |
| `kind`, `status` | `"design"`, `"answered"` |
| `answer` | Exactly `{"pick":["OPTION"]}` |
| `design_approved` | Boolean `true`, derived from the current owner pick |
| `proposal` | 64 lowercase hex digits matching PROPOSAL |
| `approved_option` | String matching OPTION |
| `design_options` | Object mapping each option to an object of change names and nonempty image URL arrays. Publication requires at least one change for OPTION. |

Other readable designs return `design_approved:false` and `approved_option:null`,
even if a superseded question still shows the pick. Ordinary choices omit the
design fields (null on lookup). To exercise dispatch's read-only design checks,
build with `cargo build -p docket-cli --no-default-features --locked`, then run
`python3 .agents/skills/verify-launcher/verify-launcher.py ../skills/skills/dispatch/scripts`
from the docket checkout. The checker uses a temporary clone-local store and
never starts a build or publishes a pull request.

Never trust raw history, a notice or
a saved verdict. Missing, stale or unreadable data stops the action. Also require
normal Go and current `capacity.next` at launch. At publication check `Tickets:`,
`Design:` and `Visual change:` in Summary and embedded Before/After pairs for each
selected change in Evidence against the final base and head. Refuse gaps.

## Build slices

The coordinator files these after review. Each visible slice needs its own design
pass first. Use the existing owner question and image review process to bootstrap
that review, without treating legacy answers as machine approvals.

1. **Read a proposal.** Round-trip a ticket proposal through creation, list, show
   and replay in a scratch clone. Old questions still read. Invalid evidence and
   agent answers fail. Upgrade strict readers before enabling new writes.
2. **Review and answer** (1, docket-1ob). Open the same images from the resting
   and expanded question. Show loading and failure. Pick, reopen, pick Neither
   and supersede with a changed proposal. Verify the current verdict from another
   worktree at every step.
3. **Dispatch** (2). Cover every table row in core and the CLI. Verify the last-slot
   example, exclusion counts, Work approvals and wake suppression in a scratch repo.
4. **Publish** (2, skills sk-77y). Exercise the launcher contract against fixtures
   and the real CLI. Refuse wrong-ticket launches and incomplete marked pull bodies.
   Preserve the unmarked path.
5. **Review a marked pull** (2, docket-1ob, docket-uj3). Run the badge replay on the
   card, including a stale response, changed body and two marked tickets. Verify
   the merge receipt and Send back paths remain separate.
6. **Prove the handoff** (3, 4, 5). Follow one real marked ticket from owner review
   through dispatch to the captured pull. Record the owner answer ID, queue and
   card evidence. Repeat with an unmarked fix. No agent clicks for the owner.
