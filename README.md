# docket

A fast local ticket tracker over plain Markdown ticket files, with a dependency graph, a
dashboard of what is building, and first-class questions for the person making decisions.

Run `docket help` for the command list, `docket ready --help` for examples,
or `docket --skill` for the agent workflow.

## Set up this checkout

With Python 3.11+, Rust stable, and Cargo's bin directory (normally `~/.cargo/bin`) on `PATH`,
run from the repo root:

```sh
python3 scripts/install.py
docket --version
git config --local core.hooksPath .foreman/hooks
docket check
```

For the paired macOS app and CLI, use `scripts/mac/install.sh` instead of the first command.
Both installers check the [consumer contract](#consumer-contract) before replacing Docket.
The hook setting applies to all worktrees of this clone. Its pre-commit hook runs `docket check`.

### Consumer contract

`docket contract --json` prints the installed contract. To see what a new build requires before
installing it, read [`consumer_contract.json`](crates/docket-core/src/consumer_contract.json) in
that checkout. In version 4, only the dotfiles guard hook must declare compatibility. Update
it before installing Docket or publishing an install receipt. After checking the candidate,
the guard hook installer writes `{"version":4}` to
`~/.config/docket/consumer-contract/guard-hook.json`.

Use that path even if `XDG_CONFIG_HOME` is set. A valid declaration is a JSON object with only
`version`, a positive integer. Missing, unreadable, or invalid files declare nothing. A higher
version also passes the check. Keep supporting older CLI versions on machines that have not
updated yet.

If an installer refuses, update the guard hook so it writes the declaration, then retry. To
proceed despite the warning, pass `--accept-behind guard-hook` to the manual installer.
`docket ready --go` warns on stderr without changing the command's result. The scheduled
updater has no override. **Waiting for hook update** clears on the next poll after the guard
hook declares a compatible version.

Version 4 drops the install requirement for the retired consumer and its launcher-only
inventory entries. The CLI commands and their replies still work as before. Version 3 added
the `paused` pickup, pause records in `ready --go` and `stalled`, and the `pause` and `resume`
commands.

A script command error with explicit `--json` writes `{"code":"…","message":"…"}` to stdout and the existing
diagnostic to stderr. Branch on `code`, not `message`: `no_matching_ask` means a slot withdrawal found
nothing to withdraw; `no_action` means no slot change was available; `not_found` means the requested record
was absent. `owner_only`, `not_allowed`, and `ask_conflict` are refusals. `invalid_arguments` and
`unknown_command` indicate invocation problems. Treat `docket_failed` and unrecognized codes as failures.
Do not infer success from the presence of JSON. Existing result records (including pull and design verdicts,
`check` reports and wait timeouts) keep their own fields and exit statuses, even on a nonzero exit.

The inventory lists command paths and flags in `commands`, positional forms in `command_arguments`, and
fields in `launcher_fields` or `guard_paths_keys`. `scalar_results` covers replies without object fields.
Field lists include keys that only appear in some variants;
`[]` marks an array item and `*` a dynamic object key. `result_codes` lists values read from existing result
records, separately from the CLI error envelope. Fields not listed are not promised by this contract.

Adding optional fields to `launcher_fields` keeps contract version 1 and leaves its test snapshot
unchanged (owner decision `docket-q-659d19e4b869019b`). Removing or changing a listed field, or
making any other contract change, requires a new version and a new test snapshot. Before removing a
pickup value, list it in `retired_pickup_values` with the retirement version. Keep the old spelling
working and listed for that release. Remove it only in a later version.

## Set up this machine

As the owner, run this in the Git checkout you want to list, on the machine
where the checkout lives:

```sh
docket repo add --owner
```

Docket creates `$XDG_CONFIG_HOME/docket/config.toml` (by default
`~/.config/docket/config.toml`) if missing. It prints the checkout and config
paths, then runs `docket check`. If the check fails, the checkout stays listed.
Fix the reported problems and run the same command again. An already listed
checkout gets checked without rewriting the config.

Repeat in each checkout. No window, Herdr connection or second machine is
needed. For a CLI-only install, add `--no-default-features` to the install
command above. For a new ticket repo or an agent request, see [Configure](#configure).

## Open the window

Run `docket ui` or, on Linux, run `docket ui install-launcher` once after installing
and choose **Docket** in the app menu. The launcher starts `docket ui` from your home
folder. Run the install command again if you move the binary. It writes
`$XDG_DATA_HOME/applications/docket.desktop` (normally `~/.local/share/applications/docket.desktop`).

On Linux, launching again reuses the open window. On Hyprland, docket asks `hyprctl`
to focus it. If focus is unavailable, the command reports that the window is already open.

## What the window shows

`docket ui` opens one window over every repo in its config. On the left, switch between
**Board**, **List**, **Graph**, **Timeline** and **Backlog**. On the right, the Decisions tabs are
**Inbox**, **Questions**, **Your steps**, **Pull requests**, **Work approvals** and **Answered**.
Questions opens by default. The panes scroll independently. Click the sidebar icon at the
right end of the ticket tabs to **Hide decisions** or **Show decisions**. When you hide
Decisions, the icon still shows how many items need you. Below 860 logical pixels,
switch panes with **Tickets** and **Decisions**. Questions, Pull requests and Answered
keep their scroll positions when you switch tabs.
Board and Graph share the map's filter, scroll position and focused epic. Graph also keeps zoom and pan.
Click the active Board or Graph tab again to see **All** at the top of the map, even with one or two epics.
Timeline keeps its scroll position and date range. Click the active Timeline tab again to reset them.

Click a ticket to read it on the right without losing your place in the ticket tab.
The ticket fills the Decisions pane. The number and **Close** stay at the top and the
actions stay at the bottom as you scroll. Click another ticket to replace it. **Close**
or Escape returns from a document to its ticket, then to the previous decision view.
If you hid Decisions, closing the ticket restores full width. In a narrow window the
ticket fills the column until you close it.

To copy a ticket ID without opening the ticket, hover over a Board card and click the
**Copy number** icon. A check mark means **Copied**.

Changing repos closes the ticket or document. When you return, each repo remembers its
ticket view, decision tab, open decision and scroll position. Unsent answers stay with
their questions until you close the window.

Drag the gap between the panes to resize them. Only the cursor changes. Press **F6**
to see a frame around the divider, then use **Left** and **Right** to move it 10 pixels.
**Escape** cancels a drag. Double-click the gap to restore the 65% ticket share.
The window remembers the share across repos and restarts. It keeps at least 548 pixels
for Tickets and 300 for Decisions without changing the saved share when the window shrinks.

### What needs your attention?

- **What needs a decision?** Choose a project and open **Work approvals** to approve work, **Questions**
  to answer a question or **Pull requests** to approve a merge. **Your steps** is for things
  only you can do, such as trying a build.
- **What's moving?** In **Work approvals**, look under **Approved**. Expand a row in **In hand**
  to check on a build, a hold or a wait for a build slot.
- **What's stuck?** Hover over the red **N stalled** count in the footer for directions.
  Open **Work approvals** and look under **Stuck · nobody on it** for the same tickets and why they stalled.
- **What didn't arrive?** An answer, approval notice or Go mark that didn't reach its
  coordinator is a priority row at the top of the Review desk, with **Resend**. Resend sends
  the notice again after rechecking what it depends on; it never writes a second answer or
  approval. A Go mark that may already have arrived offers **Open decision** instead. The
  project tab's **!** tooltip points to the desk.
- **Away from the window?** `docket inbox` shows what needs you in a terminal, for example on
  a phone over SSH. On a terminal whose owner setup docket has verified, you can answer a
  question, mark a step **Done** or **Cannot do**, and approve a pull request for exactly the
  head shown (`a` to review, then capital `A`). Each write has a separate review before it
  sends. Anywhere else every write key says **Owner access required** and changes nothing.
- **What's finished?** On the **Epic map**, choose **Finished**. When every descendant is
  closed, an open epic still needs **Close epic**. Review the count and confirm. A full
  progress bar counts direct children only.

### Ticket and decision tabs

- **Board** and **Graph**: tickets by status and by dependency. With three or more epics,
  both open an **Epic map**. On Board, progress counts direct children, while lane counts
  cover only cards on the Board. Look under **Outside epics** for **No epic**.
  Filter by state, then click an epic or use Tab and Enter to see just that epic.
  Board groups cards in three lanes: **Blocked**, **Ready** and **Building**. Use **Blocked only**
  to narrow the list or **Show Done** to include closed work.
  **Epic map** or Escape returns to the same place. With one or two epics, Board opens
  all unfinished project rows with a summary of finished projects. Graph opens the first
  graph directly. Above the graph, use the arrows to switch epics or click the counter
  (for example, **2 of 6**) to jump to another epic in the same category. The total
  includes only epics the arrows can reach. Use **Zoom out** and **Zoom in** or click the
  percentage to reset the view. On Graph, **Approve N** on the map covers ready, legacy unmarked
  tickets across all epics, even those hidden by a filter. Hover or Tab to preview the IDs.
  On Graph, **Needs** names the first outside blocker, even on an Active tile. Click **+N** for
  all blocking tickets or open the graph to see them above the chain. A local link
  highlights the blocking tile or opens its graph if the filter hides it. Escape or
  **Back to …** retraces the link. Switch to Board to see the highlighted tile or the
  focused epic’s lanes, then back to Graph to retrace the link. For **Needs repo · epic**,
  switch projects yourself.
  Only active tiles pulse. In a graph, a running ticket has a slow ring and a dot travels
  along each edge to what it unblocks.
- **List**: search by ID or title. Use **Status** to filter tickets, including closed work,
  and **Sort by** to change their order.
- **Timeline**: open tickets, longest idle first, with Backlog tickets last. Match each
  ticket's strip to the dates and legend at the top to see its last note, last commit
  and idle time. Click the title to read the ticket. Hover over a row or press Tab to
  reach **Still wanted**, **Move to Backlog**, **Close as stale** and **Copy number**.
  Confirm a close in the row. Use **Undo** there to reverse a saved change.
- **Backlog**: tickets are grouped under their epics, with a **No epic** group last. Each
  heading shows a count and **Hide tickets** or **Show tickets**, and each row says **New**,
  **Kept** or **Parked with epic**. A parked epic's heading has **Bring back epic**, which
  stays visible when folded; afterwards a receipt offers **Undo**, which refuses if any of
  those tickets changed since. On a new ticket, choose **Approve** or **Keep in Backlog**. **Approve epic + N** includes the eligible
  descendants, not the ones you chose to keep. Click a title to read the ticket, then
  **Close** to return. On a kept ticket, **Use epic approval** reopens it under an approved
  epic. **Approve** reopens and approves it. One **Undo** reverses both changes.
  Confirm **Close as stale** to close it instead.
- **Inbox**: messages from agents. The badge counts unread messages, separately from
  decisions. Open a message to mark it read. **Mark unread** puts the dot back.
  **Save** moves it to **Saved**. After **Dismiss**, you have 30 days to **Restore** it
  from **Dismissed** to its previous folder.
- **Questions**: decisions waiting on the owner, answered in place. Look for **Recommended**
  on a choice, or pick a design below its pictures. Docket notifies the asking terminal.
- **Your steps**: things only you can do. **Copy** copies a command or path without running it.
  Click the ticket ID or an underlined file to read it beside the step. In a narrow window,
  choose **Back to steps** to return. Choose **Done** for a one-click completion, or **Add result**,
  paste a short summary and choose **Done & send**. If you can't do it, choose **Cannot do** and
  give a one-line reason. The receipt shows whether the coordinator was notified. **Show done**
  lists outcomes, results and reasons by local date. Select text in a request or its history to copy it.
- **Pull requests**: open pull requests read from GitHub with `gh`. Those you can approve
  come first, then other actions such as **Send back**, then the rest. Each group lists
  the oldest first. Rows stay in place while the pointer is over the list or a control
  in it has focus. Click a row for its description and screenshots. Open a picture to
  find the controls below it. For before and after pictures, choose **Single** or **Paired**.
  **Approve on Local** records the owner's assent in docket. The button shows **Saving…**
  while docket saves it. It does not merge or submit a GitHub review.
  The selected repo and repos with something waiting are read every minute; other repos every
  5 minutes, and parked repos not in the background. When GitHub refuses a read, docket waits
  before trying again and records the refusal in its interaction log.

- **Work approvals**: **Needs your decision** lists new tickets, finished epics awaiting
  closure and older tickets without approval. Click a title to read the ticket.
  **Approve** lets the coordinator pick up work. **Keep in Backlog** leaves a new ticket
  parked. Either choice offers **Undo**. Finished epics don't count toward the tab badge.
  The window sends one notice per batch of arrivals.
  Each ticket says who raised it and from what (**Raised by**, **Source**) when it was filed
  with `docket new --provenance`, and otherwise when it was filed. Expanding a ticket shows
  **If approved now** under the queue counts: its place in line, or that a slot is free.
  On older tickets, choose **Move to Backlog** or, for a complete proposal, **Approve**.
  Approving blocked work doesn't start it. On Board, **Ready** means unblocked,
  whether approved or not.
  Hover over **Approve all ready** to preview the eligible ready tickets, then click and
  confirm. Under **Approved**, follow a link in **Waiting on you** to the step, question,
  design options or pull request. **View step** opens the request in Your steps.
  For an owner hold, you can also choose **Done** or **Cannot do** directly in Approved
  or on the ticket.
- **Answered**: past answers, newest first. The count includes legacy merge answers. Choose **Merge approvals**
  to see just those approvals or **All** to include them with other answers. Press **/** to search
  by title, question text, answer, ticket ID or pull request number. **Escape** clears the search.
  Open a row to read the full question and evidence. **Change answer** reopens it in Questions.
  **Back to list** returns to your place.

On a ticket, **Approved through epic** names the epic that granted approval. Open **Approval**
and choose **Approve separately** to keep permission even if that epic loses it. **Remove Go**
removes the ticket's own approval. Without inherited approval, it returns to Backlog.

To park a ticket, choose **Move to Backlog** beside **Approval**, in Work approvals or on
Timeline. On an approved ticket the reader parks it straight away and offers **Undo**.
If a reason field opens, type an optional reason and press Enter or click **Park**.
Escape cancels. The ticket leaves Work approvals and the Board lanes.
To park a whole epic, choose **Move to Backlog** on its Board row. A review beneath the row
says how many tickets move, how many separately approved tickets stay approved, and which
running builds are not stopped. Confirm to park the group, then **Undo** on the receipt if
needed. In Backlog, **Bring back epic** restores the epic and the tickets that moved with it.

The Backlog tab counts both new and kept tickets. Like other triage edits, the date and reason
stay in the selected checkout’s ticket file for the coordinator to commit.

```sh
docket triage app-1 park --owner --reason 'Waiting for the new design'
docket triage --backlog --json
docket triage app-1 bring-back --owner
```

Switch machines and projects with the tabs at the top. Click **Projects** for the full
picker. Type part of a name, use ↑ and ↓ to move, then press Enter to choose or Escape
to cancel. **Pin** puts a project at the top of the list. With more than five projects,
the tab row gives priority to pinned projects and those waiting on you. Pins are saved
with window state, not in the repos.

One number beside a project tells you how many items need you. Click the number on a
project tab or picker row to see the breakdown on the **Decisions** tabs:
**Questions**, **Your steps**, **Pull requests** and **Work approvals**. Waiting pull requests open
first. If the tabs don't fit, the arrow shows the count on hidden tabs. Click it to see them.
Zero stays hidden. Project badges show **9+** for ten or more. Tab arrows show **99+**
for a hundred or more.
New questions and pull requests also raise desktop notifications while the window is open.

Choose **Park** beside a project to pause new work and notices. Its shortcuts and
badges disappear, even if pinned. Open it under **Parked** or choose **Bring back**
to resume. Running builds continue. Tickets, Go marks, questions and pins stay intact.
Only the owner may do this, in the picker or from the checkout with `docket park --owner`
and `docket unpark --owner`. Docket saves `parked` in the user config, not in Git.

Each project row also has a **type button** beside Park. It shows the project's merge type
and opens the types the shared factory defines, plus Production, each with what a pull
request needs before it merges. A project with no type counts as Production; a type docket
doesn't know shows as **Unknown type** and is never offered. Moving away from Production
(or from an unknown type) asks you to confirm first, because agents can then merge that
project's pull requests without your Approve. Protected paths and one-way changes always
need Approve. The same change from a terminal is `docket project-type TYPE --owner`.
Docket writes the type to `projects.local.toml` beside the project list on this machine,
which wins over `projects.toml`, and keeps every other line as it was.

Choose **All projects** to see active projects in both panes. **Pull requests**
also includes parked projects, labelled by project. Inbox lists the newest messages first.
The oldest questions come first. The **Pull requests** tab keeps the same action order
across projects. Open a row to answer, approve or send back in the project named there.
On the left, Board, List, Timeline and Backlog are grouped by project, and Graph shows
each project's epics as tiles. A ticket action acts in
that ticket's own project. Choose a project to return to its saved view and to see that
project’s Your steps, Work approvals and Answered tabs.

The mouse Back and Forward buttons, and Alt+Left and Alt+Right, move through the places
you have been like a browser: project, tab, map filter, focused epic, ticket, question
or document. Each visit restores its own scroll, zoom and search. Going back never
repeats an action.

### Send a message to Inbox

Use a message for an answer, a finding or something the owner can try. Use a question
for a decision or a step for a required action. Supply `--ticket`, the owner's question
in `--asked`, or both. Use the ID from `docket message ls` with `docket message show`.

```sh
docket message new --from agent --ticket app-1 --title 'Search is ready' --body 'Try searching by title.'
docket message ls
docket message show m-0123456789abcdef0123456789abcdef
```

## Merge approval on the Pull requests screen

Open the pull request with “What to try” steps in the body, then stop. The owner
clicks **Approve on Local** on the **Pull requests** tab. If the repo isn't listed, name the
pull request to the owner in chat or ask for the repo to be added. Do not file a
question for a merge.

`docket question new` requires `--ticket` and refuses `--pull`. You can cite a
GitHub pull request as evidence for another decision. If its URL appears in the
title, ask or evidence, the command refuses questions with the whole word
`merge`, `approve`, `land` or `ship` in the title or ask, regardless of case.

**Approve on Local** saves a receipt for the exact pull request URL and displayed commit.
The receipt appears on the pull card, not in **Answered**. The coordinator gets
the URL. A changed head or an old question or watch receipt requires a fresh click.

Run `docket pull show <url> --json`. Require exit zero and exactly `version: 1`,
the exact `pull` URL, `head` matching the current 40-character commit ID,
`approved: true` and `reason: "owner_approved"`. Stop on any other result.
Pin an immediate merge to that same head with `--match-head-commit`.
The [guard contract](docs/specs/pull-approval.md#contract-for-the-guards)
requires both guards to switch before merges resume.

### Send a pull request back for a fix

If checks fail or the branch conflicts with its base, click **Send back**.
Docket saves the head commit and the reasons, then tells the repo’s coordinator.
It never posts to GitHub, grants approval or revokes an earlier approval.

**Sent back** shows when and who received the notice. If delivery failed or no
coordinator was available, use **Send again**. A new failing head gets a new
button. Once the pull request is mergeable, you’ll see **Approve on Local** or the
existing approval again.

```sh
docket pull sent-back
docket pull sent-back https://github.com/OWNER/REPO/pull/NUMBER --json
```

Both commands list requests newest first. The URL narrows the list to one pull
request across heads. For both `repos` and `watch`, the record lives at
`$XDG_DATA_HOME/docket/sent-back/OWNER/REPO/NUMBER/HEAD.json` (default
`~/.local/share/docket/sent-back/…`). It includes failing check names, results
and links, the conflicting base if any, the time and the delivery receipt.

### Watch pull requests without tickets

Add this top-level line to `~/.config/docket/config.toml`, before any `[table]`:

```toml
watch = ["~/dev/games/gw2", "~/dev/games/wow-addons/we_go_next_dev"]
```

Each path needs a Git checkout with a GitHub remote and an authenticated `gh`.
Don't run `docket init`. Select an outlined repo button to see just its pull requests.
The badge counts requests waiting for your action. The status line can name a connected
coordinator, but you can't start or choose one here. Returning to a ticket repo restores
its split. If both lists name the same Git repository, `repos` wins.

**Approve on Local** writes no question or checkout files. The window saves one record at
`$XDG_DATA_HOME/docket/approvals/OWNER/REPO/NUMBER/HEAD.json` (default `~/.local/share/docket/approvals/…`)
and notifies the coordinator if reachable. The notice alone is not approval.
From the same user account, verify the exact URL before merging:

```sh
docket pull show https://github.com/OWNER/REPO/pull/NUMBER --json
```

Use the same exact-head check as for ticket repos. Agents must not merge watch-only
pull requests until both guards pass the same exact-version tests and enable watch.

## Block work on another repo

List both checkouts in `repos` (see Configure) and give each a unique ticket prefix.
From the waiting checkout, run `docket dep add app-1 lib-2`. Only `tickets/app-1.md`
changes. Use `docket show app-1` or `docket tree` to see the blocker’s repo. In Work approvals,
open the blocked ticket and click the blocker under **Waiting on**.

| Blocker | Effect on readiness |
| --- | --- |
| Readable and closed | This edge clears. Other readiness rules still apply. |
| Readable and not closed | Blocked |
| Missing ID, unreadable or unconfigured repo, or ambiguous prefix | Blocked. Run `docket check` for the cause. |

Run `docket dep rm app-1 lib-2` to remove the edge, even offline. The record uses
bare IDs. Keep prefixes consistent across machines. Older versions reject the waiting
checkout with “missing blocker” until you upgrade or remove the edge.

## Keeping work moving

The owner approves work ahead of time; a coordinating agent picks it up.

```sh
docket go app-1 --owner          # approve a ticket, or an epic and everything under it
docket ready --go                # approved, unblocked, not yet started
docket ready --go --unclaimed    # excludes known slot waits; check capacity and pulls separately
```

Every ticket needs a proposal. Bugs and chores need only `## For you`, `## How to check`
and `## Visual change`. Other types need all seven [work approval headings](docs/specs/work-approval.md#what-the-agent-writes).
Keep the headings in order, including any optional ones.
`docket new --help` shows a complete example. If you saved the answers in `proposal.md`, run:

```sh
docket new 'Fix search' --type bug --body "$(cat proposal.md)"
```

Under `## Visual change`, write `No` for no visible change, or `Yes` with `design` in
`--labels` for a visible change (including copy). If the owner already specified the look,
write `Specified` and quote their words on the next line, starting each quote line with
`> `. This skips mockups, not work approval. Neither `No` nor `Specified` takes `design`.

When you ask for work directly, your chat can add `--owner-request 'your exact words'` to
`docket new`. Look under **Work approvals → Started from your message** to check the quote.
Pickup waits 30 seconds. **Undo** moves the ticket to Backlog until you approve it separately.
Undo locks when a build starts or its state is unknown. Pull requests still need your approval.

`docket check` warns about incomplete waiting tickets.
Before retrying approval, read `docket show ID` and repair with `docket update ID --body TEXT`.
Keep Notes after the answers and preserve labels: `--body` and `--labels` replace their contents.

New tickets inherit approval from an approved epic or start in Backlog. Filing with `docket new`
asks for a decision in Work approvals when there is no approval. No separate question or step is needed.
Until approved, the ticket stays out of Ready and the build queue. Keep decisions live in
`<git common dir>/docket/kept/`, shared by the clone’s worktrees. Removing the last
approval parks affected work with a dated note. To park one ticket, the owner runs
`docket triage app-1 park --owner`. Parking clears the ticket's own Go mark
and suspends inheritance. **Use epic approval** needs an approved epic. **Approve** or
`docket go ID --owner` brings the ticket back with its own approval.

For older repos, see `docket help migration` for upgrades and repairs. Run `docket check`
and review the tickets without Go. The coordinator
can run `docket park-unmarked` once per repo, then commit the changed tickets. This includes
epics omitted from `ready --unmarked`. A closed ticket with an open blocker also produces
a warning naming both tickets. Graph and Board label the blocker **in review**.

When you close an epic's last open ticket, `docket close` names the epic on stderr.
`docket check` repeats the warning in the main checkout. Board, Graph and Work approvals show
**Finished** with the count. Choose **Close epic** and confirm, or add the remaining work.
**Undo** reopens the epic without restoring Go. Unless it inherits Go, it returns to Backlog.
An empty epic isn't finished. Neither is one with parked work or an open sub-epic.

If `docket check` finds
an old mark on a Backlog ticket, it stays parked. The owner can run `docket go ID --clear --owner`
to remove the mark.

Label each Herdr build terminal with the ticket it works on. For two tickets, use
`hc run --bg --label ticket=app-1,app-2 …` (one label, no spaces). Both tickets show as
building, but the group takes one build slot. `docket capacity` counts each first ID once,
even if several terminals share it. A repo cap applies if any ID belongs to that repo.

The window sends the coordinator a one-line notice when a ticket enters the approved queue and
when a listed pull request merges or closes. Docket never starts an agent automatically. `--owner` is an
assertion, not authentication: agents are told never to pass it.

### Build slots

Build slots are shared by the projects on one machine, not across machines. Each
unparked project can claim one slot inside the machine's total. The rest are shared.
Other projects can borrow an unused guaranteed slot. If that project needs it back,
it gets the next free slot ahead of shared work. Running builds are never stopped to
make room. Parking a project stops new grants, not running builds.

The owner sets the total in **Builds** in the footer or with `docket capacity set N --owner`.
Zero pauses dispatch. **Clear** leaves the total unset, so nothing new starts. An
optional repo cap (`docket capacity set N --repo --owner`) can only reduce that repo's
slots. To change shared-slot priority, open **Projects** and drag an unparked project's
row by its grip, or select it with the arrow keys and press **Alt+Up** or **Alt+Down**.
Docket saves the order on this machine. P0, finishing work, and unblock value take
precedence over project order in the shared queue.

From the project's main checkout, run `docket capacity --json`. `next` lists this
project's live grants, not all ready approvals. Start only on a live grant for the
matching job. Free capacity alone is not permission to start. If Herdr is unavailable
or the total is unset, no new grants are available. A grant expires if unused for ten
minutes. **Work approvals → Approved** shows tickets waiting for a slot. Don't put a
ticket on hold just because it's waiting for a slot.

New starts and design rounds join the queue when they can start. For a fix round,
resume, model step-up, or build after a design pick, use `docket slot ask <id> <kind>`.
Docket refuses the ask if no build exists. A coordinator's `--self` build takes its
grant with `docket slot self <id>` and holds it until `docket slot release <id>`,
review, or close. A working turn without a grant still counts and appears in
`ungranted`.

`docket capacity report` reads the saved wait history without ranking or granting
slots. It reports slot wait and Go to start by project and job kind, even after
closed tickets lose their Go marks. See the [first live-week results](notes/2026-12-27-check-build-slots-live-week.md).

### Find stalled work

A build can finish its turn without closing its terminal. An open question, owner step,
hold or pending review takes priority over a stopped turn. Otherwise Work approvals and Board show
**turn ended**, **build blocked** or **build error**. The Board keeps claimed work in
**Building** until the coordinator deals with it. Only running turns use build slots.
Check the terminal before dispatching again. Scratch terminals (`scratch=1`)
never count as builds.

Run `docket stalled` in the checkout. Tickets waiting for a build slot are accounted for.
It lists stopped builds and otherwise unaccounted approved tickets with no running build,
open question or owner step, active hold, or open pull request naming the ticket in its
branch, title or body. A re-scope hold older than an hour counts as stalled.
A stalled blocker stalls the whole chain. The report groups those
tickets under the cause. Waiting for a Backlog ticket counts as accounted for; waiting for
a legacy unmarked ticket does not. Wayfinder work (`wayfinder:*` labels) is accounted for as
`map`, naming its `wayfinder:map` epic when it has one. The window shows the nonzero count beside Builds.

For scripts, `docket stalled --json` returns every open non-epic ticket with direct or inherited
Go. Check `skipped` for unavailable Herdr or pull request reads before acting. Missing data
can make work look stalled. Exit 0 means the read succeeded, even if tickets stalled; invalid
arguments and failed reads exit 2.

```sh
docket stalled --json | jq '.tickets[] | select(.accounted.kind | IN("stalled", "turn_ended", "build_blocked", "build_error"))'
```

`docket ui state` reports `stalled` (rows with `id`, `title`, `why`, `root`) and
`stalled_by_repo` (counts), both keyed by checkout path.

### Ask the owner to do something

Use a step for an action and a question for a decision. From your Herdr terminal, say
what the owner should do and what you'll do next. Link any non-closed ticket or leave
`--ticket` out. Repeat `--evidence` for repo-relative paths or ticket IDs. The window also
links existing file paths it recognizes in the instruction. `--copy` is optional. Use the
step ID returned by `create`, not a ticket ID.

```sh
docket step create 'Attach the drive' --then 'I will run the backup'
docket step create 'Run the migration in the main checkout' --ticket app-1 --copy 'just migrate' --then 'I will check the result'
docket step create 'Run the first backup and send the summary' --ticket app-1 --evidence backup/README.md --evidence app-2 --then 'I will verify the archive'
docket step list --json
docket step show ID
docket step withdraw ID          # only the asking terminal
docket step list --all --json    # include past outcomes
```

Steps are shared by worktrees. Do not commit them. The owner can also run
`docket step done ID --owner` (optionally with `--result '42 files copied'`) or
`docket step cannot-do ID --reason 'Drive missing' --owner`. Results go into the local record and the
coordinator notice, so leave out secrets. An unguarded notice carries only a pointer to the
record. Decline reasons never go in notices. The window retries only a confirmed refusal.
If delivery fails or is uncertain, the outcome stays saved. Check `step show ID` before acting.

### Ask the owner to pick a design

Use a `design` question when the decision is how something should look. Each option
carries the pictures the owner will judge, grouped by the change they show. His pick of
a pictured option is the approval; "Neither", a written answer, a reopened question or
a replacement proposal is not.

```sh
docket question new --ticket app-1 --kind design --title 'How should the forecast read?' \
  --ask 'Compare Trend and Alert on the station panel.' --option Peaks --option Bars \
  --design-options '{"Peaks":{"Trend":["<image url>"]},"Bars":{"Trend":["<image url>"]}}'
docket question show ID --json   # design_approved, proposal, approved_option
```

By default, use PNG links pinned to full commits on `pr-assets` in the project's one
GitHub origin. Linked projects and projects that [keep design pictures local](#keep-design-pictures-local)
use relative PNG paths instead. Either way, a proposal can have up to 16 pictures.
Design questions live only in the shared store. To change a proposal, file a new
one with `--supersedes ID`. Every reader of the store must be a docket that knows this
kind: install before creating the first one. The window card for reviewing and picking,
the launch gate and the pull request check are described in
[docs/specs/design-approval.md](docs/specs/design-approval.md) and arrive in later slices.

### Hold approved work

From a Herdr session, record what needs to happen before a build can start:

```sh
docket hold app-1 --waits-on owner --reason 'Open Filters and choose Saved. You should see your last search.'
docket hold app-2 --reason 'Wait for the new API' --waits-on lib-7
docket hold app-3 --reason 'Split the import and export tasks'  # re-scope
docket hold app-4 --reason 'Wait for review' --waits-on https://github.com/demo/app/pull/12
docket hold app-5 --reason 'Wait for the library project to return' --waits-on 'parked-repo:/absolute/main/checkout'
docket hold --list --json
docket release app-2
```

Holds live in the shared Git folder under `docket/hold/`. Release removes a hold immediately
without clearing Go. Existing `--waits-on owner` holds appear in Your steps. In the main
checkout, Done or Cannot do saves the outcome and immediately releases that exact hold.
The owner sees `--reason` as an instruction. Say what to do and what to expect.
For a command to copy, use `docket step create --copy` instead, with no hold.

The open pull request itself asks for approval. Use its URL instead of `owner` or
`step create`. This adds nothing to Your steps. `ready --go --json` shows `held`
and the URL in `hold.waits_on` without checking GitHub. After merge or close, run
`docket pull show <url>` to clear matching holds in that repository’s main checkout.
Until then, the usual release, ticket closure and Go revocation rules apply.

An open question or step already accounts for its ticket. To record why work waits,
use `--waits-on` with the open question or step ID from a configured repo instead of
`owner`. This adds no step. `ready --go --json` shows `waiting_on_you`, the ID in
`hold.waits_on`, the question title or step instruction in `hold.ask_text` and your note
in `hold.reason`. `hold --list --json` includes `other_open_ask` when another open ask
exists on the ticket. Check that ID before releasing a duplicate.

For `parked-repo:`, use the exact absolute main checkout path from `docket coordinator --json`.
The target must be parked. This hold creates no owner step and does not expire.
`docket hold --list --json` and `docket stalled --json` (under `parked_holds`, keyed by ticket ID)
include `parked_repo` and `waits_on`. They add `ready_to_resume: true` only when a successful
coordinator read confirms the project is no longer parked. If the read fails or the checkout is
missing, the signal is absent. Run `docket release <ticket-id>` to lift the hold when you resume.

Otherwise the main checkout removes a hold only after two full reads agree:
the held ticket closed, the awaited ticket or ask closed, or the owner revoked the original Go.
A blocked or temporarily missing ticket keeps its hold. An owner hold shows as **waiting on you**
even on an `in_progress` ticket unless a live build is running. It appears in `ready --go` with
the instruction in `hold.reason`, not in plain `ready`. Other held claims show as building.
The window skips held work, open linked steps and questions, and open pull requests whose branch names
include the ticket ID. It sends one ready notice when the last such wait ends.

After ten minutes unclaimed, look for **!** on the repo and check Work approvals for who was told and
when. Set `unclaimed_minutes` at the top of `config.toml` to change the delay. Receipts last
only until the window closes. `docket ui state` includes `pickup_by_repo`. The CLI stays
offline: `docket ready --go --json` includes `pickup`, any `hold`, and `pulls_checked: false`.

### Record an abandonment

In the main checkout, `docket instruction abandon TICKET --reason TEXT` asks the owner
whether to retire the current build. Only **Accept** on the question authorizes retirement.
`docket instruction list [TICKET] --json` reports accepted instructions as `pending` for a
matching build, `stale` for a missing or different build, or `handled` after an outcome.
The runner records an outcome once with `docket instruction outcome ID --acceptance TOKEN
--detail TEXT`, using the question ID and `acceptance` from the list. Docket does not retire
the build. Stop and ordinary instructions still use dispatch.

### Add a machine

With Herdr available, select **+** after the machine names. Enter a new name
and an SSH address you already use, then select **Add**. Docket checks the
connection without switching machines. It won’t install anything or ask for
credentials. If Herdr keeps a disconnected machine, it stays in the list.
For a login prompt, run `hc machine login NAME` in a terminal.

### Another machine's tab

A machine's tab works like **Local**: the same Board, List and Graph, selectable text,
pictures with the picker and viewer in visual approvals, and **Chat about this**, which
starts a missing chat session on that machine. A green bar names the machine; actions
there apply to it only. On a pull request recorded by another machine, **Approve on
NAME** stays off and the card reads **Pair both windows to approve here**: approve in
that machine's own window until signed approval is set up.

### Machines follow desktop installs

An enrolled machine builds the desktop's last good install on its own. Every five minutes it
checks which revision the desktop installed, builds that exact revision in the background and
stages it. If no docket window is open on that machine, the new build is used the next time
docket opens. If one is open, its update pill reads **Relaunch to update**; click it to switch.
Open windows and drafts are kept.

**Enroll** from a docket checkout:

    scripts/bootstrap --enroll --desktop NAME

The script prints what it will change and asks you to type `enroll`, so run it in a terminal.
`--desktop` pins the desktop by its Herdr ID. Then run `scripts/bootstrap --check`. It prints
**Enrolled for automatic updates** or **Automatic updates not enabled**. Only the owner enrolls
work_mac, and only when work policy allows it.

**Revoke** with `scripts/bootstrap --revoke`. It removes the enrollment and the schedule, so the
machine stops polling. The installed docket stays. To remove the installed files too, quit docket
and run `scripts/bootstrap --remove`, then type `remove`.

To drop a machine that no longer checks in from the enrolled list, run on the desktop
`docket updater check-in-forget NAME --json`. It refuses a machine that checked in within the last
15 minutes. A machine that is still enrolled returns at its next check-in, so revoke it there first.

The revision line under the machine strip shows only while the two revisions differ. **Here** is
this window; the other name is the far machine. Its status says what that machine's updater is doing:

| Line says | Meaning |
| --- | --- |
| Updating | Building or activating a newer revision. |
| Ready to relaunch | Staged and verified. Click **Relaunch to update** on that machine. |
| Waiting for hook update | Needs a live guard update before it can activate. Rechecks on its own. |
| Waiting for fork | An older update target is waiting on a retired consumer. Contract version 4 and later do not need it. |
| Waiting for reconnect | Cannot reach the desktop. Shows its last known revision until a fresh check agrees. |
| Retrying | The last build, check or relaunch failed. The updater retries on its own. |
| Version unknown | Its report could not be verified, or it is unreachable and has not reported a revision. Retry after reconnecting. |
| Automatic updates not enabled | The machine is not enrolled. |

**Details** shows both full revisions and a note.

When a machine is stuck, start with **Details** on its tab. Then check the machine itself:

- `scripts/bootstrap --check` shows whether it is enrolled.
- `~/.local/share/docket/updater/schedule-status.json` holds the last result in `status`, such as
  `offline`, `rejected`, `replayed`, `incompatible updater` or `ready`.
- On macOS, `schedule.out.log` and `schedule.err.log` in the same folder hold the scheduled runs.
  On Linux, run `journalctl --user -u docket-updater.service` and
  `systemctl --user list-timers docket-updater.timer`.

### Coordinators on another machine

Select the machine, then a project. **Start** runs its coordinator there, without
opening a desktop. **Focus** shows the verified terminal in this Herdr. If Focus
fails, check Herdr and refresh. It never starts a replacement. To label a running
agent, use **Work approvals → Use this one**. After a hang-up, choose **Resume coordinator**
or **Start a new one**. Select all projects for that machine’s global coordinator.
A covered project names the global coordinator; a parked project stays silent.

Install matching docket versions and a headless launcher on the other machine.
The default there is `~/.claude/skills/dispatch/scripts/coordinator-start`;
`coordinator_start` and per-project overrides still apply. It must accept
`--headless --json [--fresh | --resume-from ADDRESS] REPO` (or `--global`
instead of `REPO`) and print only `{"address":"t8"}` on success. Docket checks
the live label and checkout before confirming. It needs no remote desktop.

On another machine's tab, Work approvals, **Set build limit** and Timeline triage are
the Local controls, acting on that machine's docket. A line under the machine strip
says **Actions apply to NAME only.**, and receipts name the machine. **Approve all ready**
offers **Undo** as on Local. Keep in Backlog is not available from another machine.
That machine's coordinator is woken once when its work becomes ready and when one of
its pull requests is merged or closed; the alert here names the machine. Docket never
merges on another machine.

**Focus** on a project whose chat session is gone starts the chat there, beside the
coordinator it reported. The launcher on that machine must accept
`--pair --headless --json --expect ADDRESS REPO`; an older one refuses, and Focus
shows the coordinator with a warning instead.

### Start a coordinator

List the repo in [`repos`](#configure) first (or `watch` for pull notices only).
That entry covers its linked worktrees,
including paths written with `~` or a symlink. Without a matching entry, Docket sends
no Herdr notices, even to the original asker or a labeled coordinator. The CLI still
saves answers and prints `not a configured repo: no notice sent`.

Choose **All projects** in the project picker to start the **global coordinator**
from the footer. It runs outside all repos with `role=global-coordinator`.
Use **Focus** there to visit it or **Resume** after a hang-up. A missing global coordinator doesn't stop
repo coordinators from working.

To give a large epic its own coordinator, focus that epic on the Board or Graph. The
footer then names the epic; use **Start coordinator** there. That session carries
`role=coordinator` and `scope=<epic id>`. It launches, reviews and publishes the epic's
work, and notices about tickets under the epic go to it. Everything else stays with the
repo coordinator, including every merge, install and relaunch. Builds share the global
and repo limits. `docket ready --go --json --scope <epic id>` lists one epic's queue and
`--scope repo` the rest. A second coordinator for the same epic is a conflict; that epic's
notices fall back to the repo coordinator.

For a repo, use **Start coordinator** in the footer (**Start** when space is short). The session runs in the
**main checkout** with `role=coordinator`. Use [Build slots](#build-slots) to see what can start.

Click **Focus** beside the coordinator's name to visit that repo's coordinator. When the
global coordinator covers the repo, notices go to the global terminal and say the repo
has no coordinator. You can still start a repo session. An unlabelled agent isn't automatically chosen. To use an existing
agent, open **Work approvals** and click **Use this one**. Only that choice changes labels.

For one release, `coordinator` and `[coordinators]` remain deprecated fallbacks when
the corresponding label is absent. Label separate sessions, then remove the old address
settings. Never assign both roles to one address.

`docket coordinator --json` keeps the checkout paths at the top level and adds `global`.
A parked checkout maps to `{"source":"parked"}` with no address. Skip it, even if
`global` is available. In that checkout, `docket stalled --json` returns
`{"tickets":[],"skipped":[]}`. `docket capacity --json` returns `status: "parked"`,
`next: []` and `excluded: null`. Limits and remaining slots still describe physical
capacity; running builds still count. Do not dispatch until the owner brings it back.

Only `own` and `repo_config` expose a repo `address`. `covered` carries `global_address`
for notifications only. The old `agent` source is gone. The global source is `global`,
`global_config`, `missing`, `ended`, `offline` or `conflict`. For example:

```json
{
  "global": {"source":"global","address":"t1"},
  "/code/site": {"source":"covered","global_address":"t1"},
  "/code/app": {"source":"own","address":"t7"},
  "/code/blog": {"source":"covered","global_address":"t1","warning":"t5 cannot receive notices. Remove its role=coordinator label."}
}
```

For `/code/blog`, the only terminal labeled `role=coordinator` cannot receive notices.
The global coordinator gets them instead. Only this fallback adds `warning` to the
checkout's JSON. `docket coordinator`, `docket check` in that repo and the window
also show the warning. Without a reachable global coordinator, the repo stays
`unreachable`. Parked repos stay silent.

If the last labeled coordinator ended by hang-up, the status line says **Coordinator ended**
and how long ago. A global fallback still receives notices. Click **Resume coordinator** to
bring the session back. To start a new session instead, run `coordinator-start --focus --fresh REPO`
(or `coordinator-start --global --focus --fresh` for the global coordinator). With desktop notifications
on, the window sends one notice per ended terminal, unless a replacement is already running.
A normal exit leaves the usual Start control.

Docket looks up `coordinator-start` on `PATH` when you click. To use another executable,
set `coordinator_start` at the top of `config.toml` or override it by repo:

```toml
coordinator_start = "~/bin/coordinator-start"

[coordinator_starts]
"~/code/site" = "~/bin/site-coordinator"
```

Docket passes separate arguments, without a shell. `REPO` is the checkout path.
The window prepends its executable directory to the launcher's `PATH` so `docket` on
that child `PATH` is the running Docket, ahead of any version manager shims.

- `coordinator-start REPO` starts or reuses a coordinator. The window passes **`--focus REPO`**
  for Start and Resume. Print `repo: started at ADDRESS` or `repo: already running at ADDRESS`
  and exit 0. When the launcher resumes a session, print exactly these two lines instead:

  ```text
  repo: last coordinator OLD ended by hang-up at TIME
  repo: resumed OLD at NEW
  ```

  Docket checks the **new** address in Herdr.
- **`--focus --fresh REPO`** starts a new session instead of resuming the last one.
- **`--focus --expect ADDRESS REPO`** focuses only the indicated repo coordinator.
  Never start a terminal in this form. On success, print exactly one line, `repo: focused ADDRESS`
  or `repo: already running at ADDRESS`, with the requested address and exit 0. If the address
  is gone, no longer the coordinator, or Herdr is unavailable, exit nonzero and explain why
  on the first line of stderr.

- Global actions use `--global --focus`, `--global --focus --fresh` or
  `--global --focus --expect ADDRESS`, with **no repo argument**. Use the same replies
  with `global:` in place of `repo:`. Start must confirm `role=global-coordinator`.
  Refuse with one stderr line and exit 1. Combining `--global` and a repo is usage error 2.

Launchers must reject unknown options before doing anything. Docket treats an option error
(exit 2 or a diagnostic naming `--expect` or `--fresh`) as an outdated launcher. It never retries Focus
as Start. Docket waits up to 60 seconds for the command, then 15 seconds for Herdr to
confirm the address (and `role=coordinator` for Start). A timeout does not stop the
command. Check Herdr before trying again.

Keep the window open. When a new coordinator appears, it gets one line listing
ready, unclaimed Go marks. For new work, the window checks again on the next
full refresh (after about 15 seconds if nothing else changes). It sends one
notice only if the ticket is still ready, approved and unclaimed. A live build,
hold, linked open step or question, or matching open pull request suppresses it.
Step outcomes go out as soon as they’re saved, without waiting for a refresh.

After the window delivers a pull request approval, it tells that coordinator
once when it sees the merge: `[docket] alpha #7 is merged.` No action is needed.
The window can’t tell who merged it.

If notices are waiting, look for `!` on the project tab and the
reason beside Builds on the bottom status line. `docket check` and `docket ui state` also report delivery warnings.

The CLI and window send answers to the original asking agent first. If that
terminal is gone or renamed, the coordinator gets a pointer, not the answer text.
If delivery fails, the answer stays saved. Open the question in **Answered** and choose **Resend**.
For a question still in **Questions**, choose **Resend** there. The CLI warns on stderr and reports `"delivered": false` in JSON.

### Troubleshooting a missing Go notice

Check the coordinator terminal for an unsent draft. Herdr can hold a notice for
up to 60 seconds by default while you type. Submit or clear the draft. A busy
agent alone doesn’t prevent delivery.

Docket waits up to 75 seconds for Herdr to acknowledge a send. If a check fails
before the paste or Herdr explicitly refuses it, the window retries a ready Go
notice after 1, 2 and 4 seconds. If the paste might have happened, Docket won’t
repeat it. Ask the coordinator to run `docket capacity --json` to see the queue.

When no coordinator can receive a notice, Docket keeps it in the checkout and shows it
as waiting. It survives a restart and goes once to the next coordinator that comes up
for that epic or repo.

### Where approvals and steps live

For ticket repos the Git common directory holds `docket/approvals/` for pull
receipts, `docket/questions/` for questions and `docket/steps/` for owner steps. All worktrees see the same files. Answering
or completing a step leaves the checkout clean. Ticket edits such as parking or reopening
work still need a commit. Docket does not back up these records. Deleting the clone loses
local decisions, and another machine does not receive them.

**Upgrading questions and steps:** Update the CLI and window together. Run `docket copy-records`
in each repo, then `docket check`. The command lists the legacy files it copied, skips existing
local IDs and leaves the checkout untouched. Until copied, old files in the main checkout still
work. A local record always wins, even if a merge changes its old copy. Old binaries and other
clones may show stale approvals. Verify decisions with the updated `docket question show ID`
in the clone where the owner answered.

All worktrees of one clone share Go marks and the repo build limit. Git does not track them.
A fresh clone or a second machine gets **no marks and no repo limit**. The global limit stays
in your user config. To inspect the live files, run `git rev-parse --git-common-dir` and look
under `docket/go/<ticket-id>` (owner and UTC timestamp) and `docket/build-limit` (a number).
Closing in a linked worktree keeps the mark so the open ticket in main stays approved.
Closing in the main checkout clears it. Run `go` (including `--clear` and `--migrate`),
`triage` edits, `check --clean-go --owner` and `park-unmarked` in the main checkout.
A linked worktree shows the main checkout path and the command to run there instead.
You can still use `triage --list` and `triage --backlog` in any worktree.
When a closed ticket file arrives in main, the coordinator runs `docket check --clean-closed ID`
there to clear its leftover Go mark. This is safe to repeat. It refuses a linked checkout or
a missing or non-closed ticket. `docket check` names this repair for closed tickets. Only main
warns about marks for missing tickets: a linked checkout may predate them. The broader
`docket check --clean-go --owner` still removes both kinds in main.

From any worktree, `docket check` also warns about new or edited ticket files left uncommitted
in the main checkout for more than 24 hours since their last edit. The coordinator publishes
these edits in a records pull request.

**Upgrading:** Before removing any `go:` lines, have the owner run `docket go --migrate --owner`
in each main checkout with the new binary. It copies the marks and lists files to clean in a PR,
without editing them. Older branches still read legacy fields, but a cleared migrated mark stays
cleared. If you used `[builds.repos]`, have the owner reapply each cap with
`docket build-limit N --repo --owner` before resuming dispatch. Remove the old table; it no
longer controls capacity. Verify with `docket ready --go` and `docket capacity --json`.

## Configure

Owners can [add a checkout directly](#set-up-this-machine). Agents must request
access instead. Run these commands in the main Git checkout:

```sh
docket init --adopt    # existing tickets/ without docket.toml
docket check
docket repo request
```

For a new repo use `docket init --prefix app` instead. Skip init if `docket.toml`
already exists. Adoption writes only `docket.toml`. It needs at least one ticket
and one common ID prefix. Fix any check failures before requesting access.

Work lands on the default branch unless an epic must land all at once. To use one
branch for that epic, add these keys to `docket.toml` in a pull request to the
default branch:

```toml
work_branch = "feat/app-42-import"
work_branch_epic = "app-42"
work_branch_until = "epic-close" # or a YYYY-MM-DD date (UTC)
release_branches = ["staging"] # optional; never list the work branch here
```

After merging, fetch from `origin`, then run `docket branch --json` in any
worktree. Branch settings and the records-merge policy come from cached
`origin/<default>`, not local edits. Linked projects read branch settings from
the ticket main checkout's committed `docket.toml`. Docket never fetches.
Branch resolution requires `origin`, cached `origin/HEAD` and a cached ref for
the work branch. Without a configured or registered work branch, work targets
the default branch.

`docket check` and the `warnings` array in `docket branch --json` flag an
unrecorded epic branch, a closed epic or reached end date, and drift. Drift means
the oldest missing first-parent commit on the default branch is more than 72 hours
old. An ended branch keeps warning until the pull request into the default branch
merges and removes the `work_branch*` keys. Declared release branches never warn
and agents never merge into them. For an otherwise eligible pull request into a
release branch, `docket pull show URL --json` returns `release_branch` with
`approved: false`. `docket check` rejects a release branch used as the work branch
or an end condition other than a date or `epic-close`.

If the work branch must be named before `docket.toml` can reach the default
branch, the owner runs `docket work-branch feat/app-42-import --owner` in any checkout
of that clone. The name is stored in `docket/work-branch` under the Git common
directory: every worktree of the clone shares it, it is never committed and a
second clone or machine needs its own. Once `docket.toml` on the default branch
sets `work_branch`, the two must agree or `docket branch` refuses; the owner
then runs `docket work-branch --clear --owner`. A registered branch missing from
cached `origin` is refused, never replaced by the default branch. Linked
projects ignore the registration and keep `work_branch` in `docket.toml`.

When the work branch is not the default branch, Approve and the merge guard
accept only pull requests into the work branch that Docket recorded: a build
branch naming an existing ticket, or a URL in committed `recorded-pulls.txt`.
The window shows the rest under Other target branches or Managed on GitHub.
Docket reads the URL list from the work branch's own ref, so a record stays
visible whatever branch the main checkout is on. Record in Docket commits
`recorded-pulls.txt` only while the main checkout is on the work branch. With no
local work-branch ref, URL records are not found; build-branch matches still count. If the work branch cannot be resolved, approval is refused;
`docket pull show URL` prints why (for example, run `git remote set-head origin -a`).

Records pull requests can skip Approve. With `records_merge = true` in the same
cached `docket.toml` (off by default), a pull request into the work branch whose
every changed path, both sides of a rename included, is under `tickets/` or
`builds/` may merge once its required checks pass: every check except those in
`advisory_checks` there. `docket pull show URL --json` then answers
`approved: true`, `approved_at: null`, `reason: "records_only"`. It reads the
pull request's complete file list at that head and refuses as `unavailable` if
the list cannot be read in full. Any other path, another target, failing,
pending or missing checks, or leaving the setting off still prevents the exemption.
It also applies when the default branch is the work branch, but never in linked
projects. Merge guards allow `records_only` only after they are updated to accept it.

A project that follows its settings (`docket-n0r`) merges by its Approve setting. With the
`follows` marker file in the project's settings folder and a rule copy for the ticket,
`docket pull show URL --json` answers `approved: true`, `approved_at: null`,
`reason: "settings_allowed"` (the usual six keys; the human `pull show` text adds the setting and
risks checked) only
when the stricter of the copy and the saved setting allows that pull request at that head. The
owner's Approve at the head still wins. A missing or unreadable copy, setting or fact asks for
Approve. A project without the marker keeps today's rules exactly.

Run `docket repo status` in the checkout to see `none`, `Requested`, `Added`,
`Declined` or `Withdrawn`. Only repos listed in config count as `Added`.
To confirm the window has a pending request, look for its path in the `requests`
list from `docket ui state`.

On the Local tab, click **Review <name>** right of the machine tabs. Check the full path:
the requester, prefix and ticket count come from the request, not a verified identity.
**Add** saves the path in `repos` and loads it without restarting. **Decline**
suppresses future requests for that path. **Not now** leaves it pending.
The requester can retract a pending request with `docket repo withdraw`.
Questions, steps and holds stay out of the window until the repo is listed.
For pull requests alone, use `watch` instead.

The owner can also edit `~/.config/docket/config.toml` directly, even after declining:

```toml
repos = ["~/code/app", "~/code/site"]
notifications = true               # desktop notifications; false turns them off
owner_name = "Alex"                # optional; used in window copy only

[builds]
global = 3
```

Notices go through Herdr's `hc`; without it docket still records everything
and sends nothing. Host integrations sit behind one crate: `docs/platform.md` lists them and what
a macOS port needs.

### Project settings

Each project's approvals, stages, checks and release steps start from a template
(today's project type) and record only what differs. Open a project's **Settings** in the window's **Projects**
menu, or use `docket settings` in the checkout. Both follow the same rules and show
the same preview.

```sh
docket settings show                            # saved values beside the template's
docket settings change <setting=value> --owner  # stage a change
docket settings preview --owner                 # stricter: now; looser: later builds
docket settings save --why "..." --owner        # a new version, kept in history
docket settings history                         # who, when and why
```

- A stricter change applies at once. A looser one, or one whose direction isn't
  obvious, applies only to builds that start afterwards.
- When a build starts, docket keeps a copy of its rules that agents can't edit. At
  merge, each setting takes the stricter of that copy and the current settings. A
  build with no copy needs the owner's Approve.
- Agents can't change settings. A merge always uses the exact commit that was
  checked, and changes to the guards always need Approve.
- `docket settings connect` links this machine to the owner's private settings
  repository, and `docket settings sync` sends and receives saved settings. Until
  that one-time step, settings are saved on this machine only, and the screen says
  so. Exceptions for one machine use `docket settings local`.
- Missing or unreadable settings fall back to the last good copy, with its age.
  With no copy, everything needs Approve.

A project moves over from its type only when the owner confirms; until then it keeps
today's files and rules. Projects that have moved follow their settings at merge
(see the `settings_allowed` reason above). The full design is
[docs/specs/project-settings.md](docs/specs/project-settings.md).

### Keep design pictures local

Before filing the project's first design question, add `local_design_pictures = true`
to the main ticket checkout's `docket.toml` and commit it. Docket ignores uncommitted
edits and settings in a worktree's branch. Linked projects already use local pictures.

Save PNGs under `builds/<ticket>/evidence/` in the ticket checkout and keep the
files out of Git. Use relative paths for design questions and for the evidence of
pull requests that require design review. Docket reads the files on this machine
instead of fetching them from `pr-assets`. Ordinary pull request galleries in an
unlinked project still show GitHub images. The setting does not migrate saved
questions that already use `pr-assets` URLs.

## Watch a window

Run `docket ui`, then in another shell:

```sh
docket ui state
docket ui send graph
docket ui shot graph.png
# With Board or Graph open (use @none for No epic on Board):
docket ui send graph map active
docket ui send graph focus app-1
# Graph only: use a local blocking ticket from ui state's graph_blockers["app-1"]:
docket ui send graph follow app-1 app-2.1
docket ui send graph back
docket ui send graph map  # return without changing the filter
docket ui events --summary --follow
```

`docket ui send split 60` gives Tickets 60% of the width, subject to the pane minimums.
Use a whole percentage from 1 to 99 or `docket ui send split reset` for the default.
`ui state` reports the requested share as `split_basis_points` (6000 for 60%).

`docket ui send all-projects` combines decision queues. `docket ui send repo NAME`
returns to a single project. In `ui state`, `all_projects` reports the scope and
`repo` still identifies the ticket project.

`docket ui send pulls` and `docket ui send questions` target Decisions without changing Tickets.
`docket ui state` reports both views in `tickets` and `decisions`, plus the active `screen` and
`selection` (the pull request URL for an active pull request card). Use `docket ui send select ID`
to open a ticket and `docket ui send close` to go back one level. While reading, `decisions`
shows `Ticket` or `Document`, `ticket_selection` gives the ID and `close_to` names the return view.

`docket help ui send` lists the read-only actions. Each process listens on
`$XDG_RUNTIME_DIR/docket/<pid>.sock` (0600). With multiple windows, set
`DOCKET_WINDOW_PID` to choose one. No command starts a missing window.
`shot` uses GPUI's headless renderer with the live view, not a desktop capture.
The caller creates a new file. Pan is in hundredths of a logical pixel.

Window activity stays in `$XDG_STATE_HOME/docket/events.jsonl` (default
`~/.local/state/docket/`). At 4 MiB the window keeps one previous file as
`events.jsonl.1`. Both are shared by all windows. Filter by `pid` and `time`
(Unix milliseconds). Records include repo names, ticket and epic IDs, pointer
actions, navigation, sizes, and reloads or view builds through paint over 50 ms.
A wheel burst ends after 150 ms of quiet or a new action. Scroll records give
net delta and final pointer position; graph wheel bursts give the final zoom
and pan instead of per-tick events. Drag ends include movement in logical
pixels and resulting pan. `--summary` prints one line per action, skipping
resize noise and duplicate hits. Omit it for raw JSON lines.
No typed text or ticket contents are logged. Delete both files to clear history.

## Build options

The window embeds Geist, Lucide icons and the GitHub mark. It needs no Herdr
installation for its appearance. See [asset sources and licences](crates/docket-window/src/assets/NOTICES)
when distributing a window build. Code uses an installed monospace font.

Cargo installs a release build with `docket ui`. Add `--no-default-features` to the
install command for a CLI-only binary.

For CLI development, skip GPUI without replacing the installed binary:

```sh
cargo build --locked -p docket-cli --no-default-features
cargo test --locked -p docket-cli --no-default-features
```

Keep `-p docket-cli`: a workspace build also selects `docket-window` directly.
The project builds with or without sccache. Configure it per machine to reuse
compiled dependencies across worktrees. Keep each worktree's `target` directory
separate so parallel builds don't wait on the same lock.
