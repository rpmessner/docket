# Work approval (docket-wzf)

Before you approve work, you should know what will change and what the builder will leave alone.
Go cannot be granted to an incomplete ticket by any route; tickets that already have Go, or inherit it, are unchanged.

The title of docket-av0 promised one badge. The build also removed colour from warnings and
errors across the window. The New card showed only the first line of the reason.

## What the agent writes

Bugs and chores require only `## For you`, `## How to check` and `## Visual change`
(owner, docket-q-b7a29bbe65677737). Keep any optional answers in their usual positions.
Other types require all seven headings. Give scope two separate lines.
Use the existing `--body` option, not seven new flags. The ticket stays readable in Git.

```markdown
## For you
Each project shows how many questions need your answer. Click the count to open the oldest.
## Why now
Two builds paused yesterday. You had to open six projects to find them.
## Touches
- Project buttons and the question list order
- The last check-in time for remote projects
## Leaves alone
- Warning colours and build status dots
- Pull request and step counts
## How to check
Start with two questions in Atlas and one in Cedar. Click the 2 and answer the older one.
Both projects should now show 1. Your board selection should stay put.
## Risk or cost
A laptop can go offline with a stale count. Show when it last checked in.
## Visual change
Yes
```

Use these exact top-level `##` headings in this order, once each before `## Notes`.
A section ends at the next heading of the same or higher level. Other sections stay in
the reader. Require visible prose. Ignore bare links, comments, quotations and code blocks.
Ignore headings in those examples too. The exception for quotations is `## Visual change`:
if the owner already specified the look, write `Specified` followed immediately by one
or more nonempty `> ` lines quoting their words. This skips mockups, not work approval. An answer consisting only of `TBD`, `TODO` or its
printed prompt counts as missing. Core returns ordered answers and all gaps from one parse.

| Refusal | Exact diagnostic (`H` includes `## `) |
| --- | --- |
| Absent, empty or placeholder answer | `Missing: H.` |
| Repeated heading | `Duplicate: H. Keep one answer.` |
| Present headings out of order | `Out of order: H. Use the order below.` |
| Invalid visual answer or missing quote after `Specified` | `Invalid ## Visual change. Write Yes, No or Specified followed by a quote.` |
| `Yes` without the exact `design` label | `Add design to --labels. Keep the other labels.` |
| `No` or `Specified` with `design` | `Visual change conflicts with design. Confirm scope with the coordinator before retrying.` |

Report each applicable row once, in table order. Join heading names with `, ` in template
order. Check order among unique headings only. Check the visual value only for a single
nonempty answer and the label only for a valid value. Never suggest removing `design`.

Colour, copy and layout count as visual changes. Go does not pick a design or approve a pull
request. Follow [design approval](design-approval.md) for each marked ticket. Docket cannot
prove the prose is true. If work expands beyond the stated scope, stop and ask the owner.

## Started from your message

Only `docket new TITLE --body TEXT --owner-request TEXT` can start one new work ticket
approved **from your message**. Require the exact nonblank quote, a complete proposal,
an open non-epic ticket and `HC_TERMINAL_ID`. Without Herdr, file normally. The ordinary
form still inherits epic approval. Neither a ticket edit nor an import grants this source.

Dotfiles must allow the special form only for a live `role=owner-chat` session in its own
main checkout. Refuse coordinators, builds, other checkouts and unknown identities. Keep
direct Go and owner commands blocked. Docket cannot prove who typed a quote. A terminal
ID or `--owner` asserts identity; neither authenticates it. Pull approval remains separate.

Under the shared writer lock, save the exact quote, terminal, ticket ID and UTC filing time
once in `go/history/<id>` under the local Docket store. Publish `go/<id>` last. Read a
message grant only with matching history. `ready --go --json` reports `go.by` as
`owner_request`, not `owner`. For 30 seconds after filing, otherwise unclaimed work has
`pickup` set to `waiting_for_undo`. Neither pickup nor a ready notice may start it early.
Dependencies, design review, holds and build limits still apply.

Work approvals groups these tickets above Approved and excludes them from its count.
Undo rechecks the grant and claim before parking even a child of an approved epic. Show a
receipt and retain the quote. Lock Undo during a build or when build state is unknown.
Approving the parked ticket later creates a separate owner grant.

## Refuse the write first

Every `docket new` requires the answers, including quick captures and children of approved
epics (owner, docket-q-b86d360002a4a47e). There is no draft flag. Check the resulting ticket
before saving an update or reopen that puts it among new Backlog tickets or legacy
unmarked work in **Needs your decision**. Also reject edits that strip required answers
from a waiting ticket. Do not block parking, closing, revoking Go or recording a note
because of an old gap.
After Go, body and label edits still need a valid quote and no `design` label if the
result says `Specified`. Those edits do not require repairing unrelated legacy gaps.

On failure (owner, docket-q-752f9b7fee7b270c), exit nonzero with no success output, ticket,
notes, Go writes or notifications. Print all problems and the complete repair instructions
on stderr. This is the exact error for two missing answers:

```text
docket new: nothing saved. Missing: ## Leaves alone, ## Risk or cost.
Retry the same command with --body containing these headings in order.
For Yes, include design in --labels. For No or Specified, the ticket must not be marked design.
After Specified, quote the owner's words on the next lines, each starting with > and a space.
Put your answer below each heading. Replace the prompts, not the headings.
## For you
What will you see or be able to do?
## Why now
What makes it worth doing now?
## Touches
Where will behaviour change?
## Leaves alone
What is out of scope?
## How to check
What action gives what result?
## Risk or cost
What could go wrong or what will it cost?
## Visual change
Yes, No or Specified
```

After `nothing saved.` insert the applicable diagnostics separated by spaces. For an existing
ticket use `docket COMMAND ID: nothing saved.` Replace the retry line with these lines:

```text
Read docket show ID. Preserve Notes and existing labels. Both options replace their contents.
Repair with docket update ID --body TEXT [--labels NAMES], then retry the original action.
```

For `update` use `Retry docket update ID with the corrected --body and all intended options.`
instead of the last line so the agent does not repeat the bad edit.

## Work approvals

Keep incomplete tickets already waiting visible but unapprovable until fixed (owner,
docket-q-70ed70a682d19587). Treat hand-written tickets the same way. Do not migrate on read,
change counts or send fresh arrival notices. `docket check` warns with each affected waiting
ID and its gaps. Old gaps alone do not make the repository unreadable or fail `check`.

The owner asked to see wrapping before choosing (docket-q-ae8e4b0fc111d379).
He chose **B, highlighted scope** (docket-q-ac12efa034767819). Use the colours from docket-jei.
On legacy rows, put the verdict opposite the metadata, then the linked title and
the For you answer. Stack labels above answers across the full pane. Give Touches and Leaves
alone separate shaded rows. Keep list items and paragraph breaks. Use the theme's ready
and stopped colours alongside the verdict words. Long text scrolls with the list, without
an inner scrollbar or a Show more link.

PR #236 (docket-4kb.10) grouped New, finished epics and legacy unmarked work under
**Needs your decision**.
The original design called for the same full proposal on every waiting ticket. Today only
legacy rows show the verdict, type, blocker context and full answers before the actions.
New rows show the linked title, ID, **New** and an epic's open descendant count.
Open the title to read the proposal. If answers are missing, the row also shows the
available answers and gaps below **Keep in Backlog**. Never truncate scope.
Keep the current empty state, receipts, Undo, pickup rules and Approved rows.
The window still shows a matching branch pull as `waiting_on_you`. The CLI dispatch
queue uses `in_review` for otherwise unclaimed work with an open pull (docket §33a).

| Legacy unmarked ticket | Card and action |
| --- | --- |
| Complete | `Ready for review`. Offer Approve and the existing Backlog action. For Yes show `Yes · Design approval required`. |
| Incomplete | `Not ready`. Show available answers and every gap beside the actions, e.g. `Missing: Leaves alone, Risk or cost`. Keep the Backlog action only. |
| Changed or unreadable since display | Refuse without writing. Show the reason and ask for a fresh review. Recompute after reload. |

Derived from docket-q-752f9b7fee7b270c and docket-q-b86d360002a4a47e: check every direct
Go grant in core, including Backlog, bulk, keyboard, remote and owner CLI actions. Parking
cannot bypass the check. Recheck the current answers under the existing write lock and,
for cards, compare the revision the owner saw. No alternate input may approve a refused card.
**Approve all ready** counts only complete, otherwise eligible legacy rows. If any confirmed row changes, refuse the whole batch.

## Build slices and checks

Use each block verbatim as `--body`. Add `--labels design` for Yes. Build in order and
release the command and card together so the owner sees why a grant failed.

### 1. Check the six answers in core

```markdown
## For you
The command and the card will agree on which answers are missing. This slice adds the shared check only.
## Why now
The badge ticket passed review without naming the warnings that would lose colour.
## Touches
The core ticket validator, Markdown sections and design label checks in the Work approval spec.
## Leaves alone
Ticket storage, Go writes, command output and the window.
## How to check
Replay docket-av0 and a short complete chore. Only the chore passes. Table-test each refusal,
both scope lines missing together, examples inside code and Notes, and conflicting labels.
## Risk or cost
A quoted heading could pass as a real answer. Test against rendered Markdown structure.
## Visual change
No
```

### 2. Refuse incomplete filings and direct Go grants

This counts as a visual change because it changes the copy people read on the command line.

```markdown
## For you
An agent must correct an incomplete filing before you see it. The command names every gap and shows how to retry.
## Why now
A card alone cannot stop another command from granting Go on a title.
## Touches
Core writes under lock, every direct grant, new, update, reopen, check warnings, CLI help and agent examples.
## Leaves alone
Existing marks, inherited Go, parking, ticket format, the window and pull approval.
## How to check
In a scratch repo, omit both scope lines. Compare stderr with the Work approval spec and retry from that alone.
Verify no partial writes on refusal, even for bulk grants and racing edits. Check an approved epic's new child,
reopen, a hand-written ticket, a check warning and a repair that preserves Notes.
## Risk or cost
Old scripts that file only a title will fail. Update callers and fixtures before enabling the rule.
## Visual change
No
```

### 3. Show the full scope on Work approvals

```markdown
## For you
Read the proposal and its limits before you approve. Two shaded rows separate what changes from what stays put.
## Why now
The first line hides scope. The owner picked layout B with realistic wrapping in docket-q-ac12efa034767819.
## Touches
New and legacy waiting cards, their actions, bulk eligibility and rendered input tests at 658 and 1198.
## Leaves alone
Approved rows, pickup, the ticket reader, project counts and design or pull approval decisions.
## How to check
Render the full proposal, long risk, two gaps and short chore. Check scrolling, both named gaps, reader,
parking and Undo. Try individual and mixed bulk approval before repair, after a concurrent edit and after reload.
Only a complete unchanged ticket can receive Go.
## Risk or cost
Long answers push actions below the fold. Keep them after the answers so a risk cannot hide behind Show more.
## Visual change
Yes
```
