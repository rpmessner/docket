# docket

Status: approved by the owner on 2026-12-12.

Map: `tickets/dot-vi4.md` in the dotfiles repo. Research and decisions it cites:
`builds/dot-vi4.1/report.md` (ticket format contract and quirks), `builds/dot-vi4.4/report.md` (Open
Factory Spec), `builds/dot-vi4.11/report.md` (Rust guardrails, full lint config), all in dotfiles.
Prototypes: the interim Herdr view (removed at cutover; kept on branch `feat/interim-herdr-view`) and the native window probe on branch `probe/gpui-window`.

## Goal

One Rust binary, `docket`, that reads and writes the existing `tickets/` Markdown files, owns the document
layout, keeps questions as first-class records with history, and opens a native window showing what is
building, the dependency graph, the open questions with their evidence, and any ticket or document in full.

## Why

The owner plans work as tickets with dependencies and runs builds as agent sessions in Herdr. Today the ticket
files are read by foreman's CLI, a parked Elixir app that takes about 276 ms per command and has no view he
can open. He wants to see what is building and what is blocked at a glance, walk the dependency graph,
answer agents' questions with the evidence in front of him, and later trace back through those questions
and decisions in a retro. Beads was dropped because its database bogged the machine down, so this must be
light. Success: he keeps one window open beside Herdr, answers a question by clicking a card, and the
waiting agent carries on.

## Non-goals

- A database, an always-on daemon, or a web interface. The window is the only long-running process, and
  only while it is open.
- General ticket format migration. Decision 33 retires the legacy `go` field.
- A factory runtime or an Open Factory Spec interpreter.
- Launching, steering or closing build sessions. Herdr and the `dispatch` skill do that.
- General ticket editing in the window (create, re-parent, change dependencies). Decision 34
  permits only owner triage edits and their guarded Undo.
- Viewing state charts in the window, one coordinator per initiative, sync with Linear, GitHub Issues or
  beads, accounts, multi-user use.
- Cutting over repos other than dotfiles, skills and docket. The rest stay on foreman's ticket verbs until
  the owner onboards them.
- Windows builds of the window. The CLI must build anywhere Rust does; the window targets Linux on
  Wayland and [macOS](macos.md).

Anti-goals: a tool that is slow enough to notice, that needs something running before a ticket can be
read, or whose view disagrees with its command line.

## Decisions

### Shape

1. (user) Rust, one repo, one binary. `docket <verb>` is the command line; `docket ui` opens the window.
   Both use the same core library, so they cannot disagree.
2. (user) No database and no service. Every command reads the files, acts and exits. The window watches
   the files while it is open.
3. (agent call) Three layers with one-way dependencies: a core library (ticket and question files, graph,
   layout, document rules; no terminal or window code), the command line, and the window. Graph layering,
   row ordering and edge routing live in the core so the window and `docket graph --json` share them.
4. (user, placement by agent call) Rust guardrails as approved on the map: the strict lint table, `clippy.toml`, cargo-deny, the
   lint-floor check and the gate commands from the guardrails report; the adapted Rust skill set; a global
   commit-hook rule that refuses an agent commit touching the lint configuration. The lints live in one
   workspace-level table that every crate inherits, apart from dependency lists, and the hook guards that
   table and the lint tool files, not whole manifests, so adding a dependency is not blocked. The first
   commit that creates the lint configuration is the one exception, and the owner approves it. The lint table is never relaxed for
   the window's pixel arithmetic. Where an operation needs it, the code carries a site-level
   `#[expect(..., reason = ...)]`; the guard counts these against a protected baseline that starts at
   zero, so each increase is approved by the owner. (Changed 2026-12-12 at the first build: no window code
   exists yet to show which exceptions are real.)
5. (agent call) State is modelled as a small transition table with a pure step function returning effects
   as data, per the house rule: ticket status, question status, and the window's screen and drawer state.

5a. (user, 2026-12-12) Every state machine is declared with an in-house crate, `docket-fsm`: one
    declarative macro with no dependencies that generates the state and event types, an exhaustive
    pure step function returning effects as data (an unhandled state and event pair is a compile
    error), and the same rules as a constant table for diagram export and generic tests. An illegal
    move on a state read from disk is refused at run time. If a feature needs nested states, parallel
    regions or history, adopt the `state-machines` crate instead of growing the macro. Research:
    `notes/2026-12-12-research-rust-state-machine-library.md`.

### Tickets

6a. (user, 2026-12-12) Reading uses a YAML library, so docket reads any frontmatter foreman reads and can
    read Open Factory Spec files later; values are then checked against typed fields. Writing uses a
    hand-written canonical printer, because no YAML library preserves bytes. This replaces the guardrails
    research's "the parser is hand-written"; the banned YAML crates stay banned.
6. (user) The ticket file format is unchanged: the same required keys, the same canonical written form,
   the same id scheme. `docket` output for an existing ticket matches foreman's except for the fixes below.
7. (user) Quirks fixed: ids sort naturally (`.2` before `.10`); dates are local; `ready` leaves out a
   ticket whose parent is closed; a failed write exits non-zero; the unused hold status is dropped.
8. (user) One new optional key, `stage`, set with `docket stage <id> <name>` and cleared with
   `docket stage <id> --clear`. It is free text owned by whatever factory or coordinator uses it; docket
   stores and shows it and gives it no meaning. Build state is never written into a ticket file.
9. (agent call) Foreman's checker rejects a file with a `stage` key (probed). So a repo uses `stage` only
   after it has cut over to `docket check`; `docket check` warns if a `stage` key appears in a repo whose
   hooks still call foreman. Questions require cut-over but no longer create a checkout folder (42).
10. (user) Commands keep foreman's verb names: `new`, `show`, `ls`, `ready`, `update`, `note`, `close`,
    `reopen`, `dep`, `tree`, `check`, `doc path`. Added: `graph`, `stage`, `question`, `ui`. Output is
    JSON when piped and readable text on a terminal; `--json` forces JSON.
    (Builder decision) In a new Git checkout, `docket init [--prefix P]` creates `tickets/` and
    `docket.toml` (default prefix `app`), reports both paths and refuses to overwrite either.
    `docket init --adopt` infers one prefix from existing ticket IDs, rejecting empty or
    mixed sets. Write only `docket.toml`. In a legacy checkout preserve working commands;
    when setup is missing say `run docket init --adopt`.
11. (user) `docket graph --json [<epic>]` gives, per epic: nodes with state, layer, row, unlock count and
    documents; edges with their waypoints. Node states are `closed`, `building`, `ready`, `blocked`.
12. (docket-cl2) Read `ticket=<id>` and native status from `hc get` for live terminals.
    Ignore finished terminals and `scratch=1`, even with a ticket label. Only `working` or
    a terminal without a recognised status counts as building. Count each running terminal
    once for capacity. For each ticket prefer building, then error, blocked, then done/idle;
    break ties by terminal address. If Herdr is unavailable, liveness and capacity are unknown;
    graph views fall back to `in_progress`.
13. (agent call) Checkout-local commands use the current directory's repo. The window and
    cross-project commands use the repo paths in user config. No registry service. Each
    cut-over repo carries a small tracked `docket.toml` with its id prefix and its document allowances
    (the values foreman's config holds today). For a repo not yet cut over, docket infers the prefix from
    the existing tickets and reads foreman's config read-only, so the two cannot drift.
    Only `work_branch` comes from `docket.toml` on the cached `origin/<default>` branch.
    `docket branch --json` resolves `default_branch` from cached `origin/HEAD` without fetching.
    If the file or key is absent, `work_branch` equals `default_branch`. An unreadable or invalid
    file or a missing cached target causes a refusal naming the file at the ref.
    Without a link, the owner may register a work branch locally with `docket work-branch NAME
    --owner` (`<git common dir>/docket/work-branch`, one name and a newline). It applies when
    the cached default branch's `docket.toml` sets no `work_branch`; when both are set they must
    match. A disagreement, an unreadable registration or a registered branch missing from cached
    `origin` is refused, never resolved to the default branch. Linked projects ignore it.
    (docket-nu9) Wherever the resolved work branch is not the default branch, approval and the
    merge guard admit only recorded pull requests into it, as for linked projects; checks and
    base freshness stay linked-only. An unresolved work branch refuses approval
    (`work_branch_unresolved`).
    (docket-0my) `records_merge = true` in that same cached `origin/<default>:docket.toml`
    (default false, never the working tree; ignored by linked projects and where the
    work branch is the default branch) lets a pull request without an owner approval
    for its head (`missing`, `stale` or `unrecorded`) merge into the resolved work
    branch when its complete GitHub file list at the live head (paged, count equal to
    `changedFiles`, at most 3000; both sides of a rename) is non-empty and entirely
    under `tickets/` or `builds/` (owner decision docket-q-1accdba2dd1b728a), and its
    required checks pass: all checks except `advisory_checks`
    from the same blob (decision 38). A project that follows its settings
    (docket-n0r.3) answers `settings_allowed`, with a `why`, only when the stricter of the
    build's rule copy and the saved settings allows the pull request at the pinned head.
    `pull show` answers `records_only` with
    `approved: true` and `approved_at: null`. An unreadable list is `unavailable`;
    failing, pending or missing required checks give `checks_*`; anything else keeps
    the owner verdict.

### Local setup (docket-ftn)

Run `docket repo add --owner` inside a Git checkout on the machine being set up.
No path argument, window or Herdr connection is required. Discover the checkout
before writing. Create the platform config directory and file if absent. Under
the config lock, append the root to `repos` only if not already listed. Preserve
other settings and comments. Do not read or decide requests. Report the checkout,
config path and whether it was added, then report the same checks as `docket check`
even on a repeat run. JSON: `repo`, `config`, `added`, `check`. A failed check
exits 2 and leaves the listing intact. Agents use `docket repo request` instead.

Without config, bare `docket`, `docket coordinator` and local `docket ui` exit 2
and name the missing file and setup command. Explicit help, checkout-local work,
requests and the remote snapshot protocol still work without config.

### Repo requests (docket-ir2)

`docket repo request` snapshots the main checkout path, requester, prefix and ticket
count into `$XDG_DATA_HOME/docket/requests.json` (default `~/.local/share/docket`).
The window watches that directory independently of config. Request data is untrusted:
show an outlined Review button without selecting, probing or watching the checkout.
Show the path and effect before Add. Only the window's Add click may act on a request to validate the
checkout and atomically append to `repos`, retaining config comments and other keys.
Never infer membership from the request file. The config watch reloads the repo.

| State | repo request | repo withdraw | Add | Decline |
| --- | --- | --- | --- | --- |
| Withdrawn or absent | Requested | refuse | refuse | refuse |
| Requested | refuse | Withdrawn | Added | Declined |
| Added or Declined | refuse | refuse | refuse | refuse |

`docket repo request` prints Requested, then tells the caller the owner sees
Review <name> on the window's Local tab, right of the machine tabs, and to check
`docket repo status`.
`docket repo status` reads only: it reports Added if config lists the repo,
otherwise Requested, Declined, Withdrawn or none (including a stale Added record).
Withdrawal retains the snapshot as Withdrawn. Declined explains that the owner
can still add the repo by hand. Both commands return `status` and, when present,
`next` in JSON. `docket ui state` includes `requests` for pending reviews only,
with `path`, `prefix`, `tickets`, `requester` and `state` (Requested).

Not now leaves the request pending. The owner can still list a declined path manually.
A changed request requires a fresh review. No command or window automation action
accepts a request. `watch` alone does not count as a ticket repo.

### Documents

14. (user) docket owns the document layout foreman enforces today: `builds/<ticket>/` (brief, message,
    report, review, loop, plan, pr, evidence), `notes/<date>-<kind>-<slug>.md`, `docs/specs/`, `docs/adr/`,
    plus legacy `questions/`. `docket doc path` hands out paths; `docket check` refuses a newly added
    Markdown or HTML document anywhere else, with the same exemptions foreman has.
    Plain `check` checks staged additions and legacy folders; `check --all` scans tracked and non-ignored
    untracked files on disk. Standard layout and `[docs] allow` exemptions apply first. For other Markdown
    and HTML files under `[docs] legacy` folders, both commands use these rules:

    | Path in a legacy folder | `check` | `check --all` |
    | --- | --- | --- |
    | Tracked in HEAD, even if edited | Count as legacy | Count as legacy |
    | Staged addition | Error | Error |
    | Untracked, not ignored | Error | Error |
    | Renamed within or into the folder | Error at new path | Error at new path |

    Errors suggest a `docket doc path` command for the new document.
15. (user) A ticket's documents are whatever sits in its build folder; the window lists them on the ticket.

### Questions

For proposals, dispatch and captures before Approve, see [Design approval](design-approval.md).

The Decisions pane opens on **Questions**. Tabs are 35 px high with 12.5 px labels.
When tabs overflow, the wheel, drag and edge chevrons scroll by whole tabs without changing selection.
A shaded chevron marks the side hiding the selected tab. Each chevron sums the hidden counts
(omit zero, cap at 99+, exclude Answered). Opening, selecting a tab or resizing reveals the selection.

Board, List, Graph, Timeline, Backlog and Answered inset headers and rows 16 logical pixels
from the pane edge. The selected tab shares the pane's background (docket-jei replaced the underline).

Answered cards move to **Answered**. Its plain count in
parentheses is hidden at zero and includes merge approvals, which the default **No merges** filter hides. Choose **Multiple choice** (one or several options),
**Approvals**, **Written answers**, **Merge approvals** or **All**. The selected pill shows the
matching count. Filters describe the question, not how it was answered. Press `/`
to search titles, asks, answers, ticket IDs and pull request numbers. Escape clears the search.

Show the newest answer first. Each row shows the local date (include the year outside the current
year), title, short answer and ticket ID or pull request number. Show the kind when space permits.
Lay out only the visible rows. Opening a row shows the full card, including evidence and **Change
answer**. Changing the answer reopens the question in Questions. The tab and the opened row each
create a history entry. Typing or changing the filter does not. Keep the list position on reload,
**Back to list**, and history back and forward.

16. (user) A question is a first-class record, one Markdown file per question. Answered questions
    remain as history. All worktrees read the same record (42).
17. (agent call) A question file holds: id, exactly one of `ticket` or `pull`, title, kind, options, the asker's
    recommendation, who asked (the Herdr terminal's name and address as `hc` reports them), status, created and
    answered times, the answer, and in its body the ask in full, an evidence list, and an appended history
    of every answer and reopening. Evidence entries are a document path in the repo, a ticket id, or a URL.
    Ids use the repo's prefix with a `q` marker so they never collide with ticket ids.
18. (user) Card kinds, each a shape in the window: `confirm` (accept the recommendation), `choice` (pick
    one), `multi` (pick any), `text` (write an answer). Every kind also allows a written answer, "ask for
    more evidence" and "not now".
    **Legacy pull questions:** docket-of9 replaced merge confirmations with [pull receipts](pull-approval.md).
    The following pull rules describe old records.
    A merge request was a `confirm` question whose evidence is the pull
    request. Only `confirm` may concern a `pull`, a canonical `https://github.com/OWNER/REPO/pull/NUMBER`
    URL. Creation adds it to evidence. A second pull request URL would authorize another merge
    and is refused. Files omit the unused field; JSON returns it as null.
    The ticket-only `design` kind adds named pictured options and a replayed verdict
    in `question show --json`. In `--design-options`, map each pictured option to
    change names with `{"before":"OLD","after":"NEW"}` or `{"after":"NEW"}`.
    File the optional shared `before` once per change. List evidence in option
    and change order, before then after, without repeating shared pictures.
    Legacy lists retain their original hashes and cannot mix with named sides.
    See [Design approval](design-approval.md#proposal-and-answer)
    for its format and rollout. It cannot authorize a merge.
19. (agent call) Commands: `docket question new` (requires `--ticket`, kind, title and ask; refuses `--pull`; evidence and
    recommendation strongly expected and warned about when missing), `ls`, `show`, `answer`, `withdraw`,
    `evidence` (the asker adds evidence, returning a `needs evidence` question to `open`), `reopen`
    (the owner's "change answer"), and `wait <id> [--timeout]`. `wait` returns when the question is
    `answered`, `needs evidence` or `withdrawn`, printing the status and any answer; it keeps waiting
    through `open` and `set aside`. It watches the file and needs no service.
20. (user) Answering in the window writes the answer to the file first, then sends it to the asking
    session's terminal through Herdr. The file is the record; the message only wakes the asker. If the
    send fails, the answer is still recorded, the card says it was not delivered, and `wait` still returns.
21. (legacy; superseded by [single approval](pull-approval.md)) Before cutover the global hook blocks
    `gh pr merge` unless `docket question ls --json` reports an accepted `confirm` question with that
    exact pull request URL in evidence. The final `accept` history entry's optional `head` must equal
    the full current GitHub `headRefOid`. No earlier entry counts after reopening. Headless records
    count only for already merged pulls, never to authorize a merge. Refuse unknown heads; pin the
    merge to the approved commit. No migration. A generic answer does not bind a head.

Question states:

| State | Meaning |
| --- | --- |
| open | Waiting on the owner |
| set aside | The owner chose "not now"; still counted as waiting |
| needs evidence | The owner asked for more evidence; waiting on the asker |
| answered | An answer is recorded |
| withdrawn | The asker no longer needs it |

| Event | From | To |
| --- | --- | --- |
| asker creates it | (none) | open |
| The owner answers (accept, pick or write) | open, set aside | answered |
| The owner picks "not now" | open | set aside |
| The owner asks for more evidence | open, set aside | needs evidence |
| asker adds evidence | needs evidence | open |
| The owner changes the answer | answered | open |
| asker withdraws it | open, set aside, needs evidence | withdrawn |

Rules, in the owner's terms:

- A question is never deleted, and every answer it ever had stays in its history.
- Only the owner answers. An agent can create, add evidence to, or withdraw a question, never answer one.
- An answer is on disk before anything is sent.
- Before docket-of9, a merge required an accepted `confirm` question. Now only a pull receipt for the current head counts (22c).
- Changing an answer reopens the question and tells the asker; it does not silently replace the old one.
- A withdrawn question cannot be answered.

### Messages (docket-y88)

- `docket message new --from NAME [--ticket ID] [--asked TEXT] --title TEXT (--body TEXT | --body-file PATH|-) [--evidence REF]...` files an answer, finding or optional preview. Include a ticket or the owner's words, or both. Leave progress in the terminal, decisions in Questions and required actions in Your steps. Messages never hold or approve work.
- One `<git common dir>/docket/messages/m-<32 hex digits>.md` per message. JSON metadata between `---` lines records ID, creation time, author, title, optional ticket and question, evidence references, state and dismissal (time and prior state). The remaining bytes are the Markdown body. Linked checkouts share the same files and lock. `message ls` and `message show ID` support `--json`; neither marks a message read.
- Inbox comes first in Decisions; Questions remains the default. Only opening an unread message in the window marks it read. The owner can mark it unread again, save it or dismiss it. Saved messages can move back as read or be dismissed. Restore returns a dismissed message to its previous list. A scan deletes records still dismissed after 30 days under the same lock as Restore. Corrupt records are reported, not deleted.

### Window

22. (user) A native window on GPUI, opened by `docket ui`. Layout and behaviour follow the accepted
    prototype: a repo switcher; a bottom bar switching Dashboard, Graph and Questions; a drawer on the
    right for one ticket or one document.
22a. (user, 2026-12-13) The Dashboard is a board. After using the first build, the owner asked for a kanban
    layout and accepted a mock-up as the starting point: four columns in flow order (Blocked, Ready,
    Building, Done), one row per epic with its progress, tickets without a parent in a last row, finished
    epics collapsed to one line, Done showing only the most recent few. It is read-only. This replaces the
    prototype's three-column Dashboard in decision 22; the bottom bar reads Board.
    **Current layout:** docket-dnc.37.3 replaced the bottom bar and drawer with Tickets and Decisions panes.
    Decision 46 (docket-4kb.4) replaces the four fixed columns with lanes and optional **Show Done**.
22b. (user, 2026-12-13) Herdr runs, docket records. Herdr owns what is live (terminals, sessions, spaces,
    keys); docket owns the record (tickets, dependencies, questions, documents) and views of it. Docket may
    read Herdr and works without it; Herdr stores no ticket state; anything that connects the two (launching
    a build for a ticket, notifying a terminal) is glue outside both. The window stays its own program, not
    a Herdr panel. One narrow exception (user, 2026-12-13, question docket-q-1e1dac3b6f14f0ee): after
    an answer is written, both window and CLI notify the live asking terminal if its name still matches
    and the agent is in the foreground. Otherwise they send the repo coordinator a pointer, never answer
    text. If neither is reachable the window reports the saved answer and offers Resend; the CLI warns
    on stderr and returns `delivered: false` in JSON without failing the write. Never automatically
    repeat an attempted send. Missing Herdr never undoes an answer. The interim tickets view inside
    Herdr is retired at cutover.
22c. (user, 2026-12-13) The window may read GitHub through `gh pr list` in each configured
    checkout. GitHub stays the source of truth. **Approve on Local** writes one [receipt](pull-approval.md)
    for this URL and head. It does not answer or create a question.
    On both `repos` and `watch`, save the displayed head. Any change, even a clean base update,
    makes the pull wait again, including its badge and notices. Show “Approved at an earlier version”
    and the number of new commits (GitHub compare `ahead_by` from the last approved head). If the
    comparison fails say “changed since you approved”; if no head was recorded say the previous
    commit is unknown. Offer Approve again under the usual check and conflict rules.
    An inferred ticket is a hint, never required or created. Approve never reviews or merges on GitHub.
    On a resting project pull card, show “View N screenshots” in the header without changing card
    height (docket-1ob, owner choice A, docket-q-54eb0bb16417919b). Count the reader’s distinct
    eligible images, including tables, without fetching them. Omit the button at zero. Clicking loads
    only that pull’s gallery, shows progress, then opens the slideshow at the first available image.
    Report unavailable images on the card and offer Retry if none load. Escape returns to the same
    list position. Viewing screenshots neither opens the reader nor records a decision.
    Herdr notices require a match by canonical Git common directory. Linked worktrees count.
    Answers (including direct replies in 22b), Go and triage require `repos`. Only pull notices
    (approval, merged, closed) also accept `watch`. For all other notices a watch-only match
    is `NotConfigured`, even with a named coordinator.
    Without a match, including when config is absent, resolution returns `NotConfigured`
    before checking live agents or addresses. The CLI saves the action, exits successfully
    and prints `this repo is not in the owner's docket config; the window will not show this; run docket repo request`
    once on stderr. The same warning applies to `question new`, `step create` and `hold` (not `--list`).
    For coordinator notices, follow decision 43: the checkout's own coordinator first,
    then global coverage, never an implicit foreground agent. Multiple matches for the
    requested role stop delivery. Both paths and `repos` expand `~`. Without a coordinator
    approvals stay local.
    The window catches up a new coordinator with one wake for the ready, approved, unclaimed queue.
    On disappearance from the open list, check the pull outcome. For a merge, send
    `[docket] <repo> #N is merged.` once per URL in this window, only to the current
    coordinator if this window delivered the approval to it. If the forced refresh sees
    the merge before approval delivery completes, wait for successful delivery. The window
    cannot identify the merging session. Closed-without-merge notices are unchanged.

    **Pull-only checkouts** (owner, docket-q-512fbc46dc65747f). Top-level config:

    ```toml
    watch = ["~/dev/games/gw2", "~/dev/games/wow-addons/we_go_next_dev"]
    ```

    Expand `~` and prefer `repos` on overlap. A watched Git checkout needs a GitHub remote,
    not tickets. Never initialize it, read its ticket or question stores, or write into it.
    Its muted button counts only waiting pulls. Selecting it shows Pull requests full width
    with “Watched for pull requests only.” above the list. No divider, Tickets, Decisions,
    Work approvals, Backlog, Questions, Answered or ticket health warning. The watch sentence is selectable.
    Show only a resolved coordinator's name in the status line, never Start or Choose controls.
    Preserve the normal split preference.

    Watched Approve writes only to the local data directory, never the checkout.
    Both stores use the same [live verdict](pull-approval.md#contract-for-the-guards).
    Legacy history, a message or a successful exit alone never authorizes merging.
    Refuse agent merges for watch-only targets until both guards pass identical tests.

22d. While the window runs, new open questions and unapproved pull requests raise normal desktop
    notifications with the repo and title (plus the pull number). Startup sends at most one count
    summary. Repeat reads, local actions and the active window's current list in the same repo
    don't raise notices. Top-level `notifications = false` disables desktop notices only.
23. (user) Graph: layered left to right; right-angle edges with rounded corners; all edges into one ticket
    share a track and no two bundles share one; long edges pass through reserved empty slots, never across
    a card; solid lines with an arrowhead at the receiving ticket; grey when the blocker is closed, the
    blocked colour when it is open. Clicking a ticket highlights its edges and fades the rest. Drag pans;
    scroll zooms between 25% and 300%, keeping the point under the cursor fixed.
24. (agent call) Layout method: longest-path layering, a virtual waypoint in every layer a long edge
    crosses (one chain per source), repeated barycenter sweeps keeping the pass with the fewest crossings,
    then per-gutter track ordering. Written in the core; no layout library.
25. (user) In the split layout the reader fills the Decisions pane (docket-dnc.37.3, docket-4kb.11).
    Original drawer contents: ticket metadata, what it waits on, what it unblocks, its documents, and the full
    ticket text rendered as Markdown; a document opens in the same drawer with a way back. A ticket with
    an open question shows a link to it, and its graph node carries a badge.
26. (agent call) The window follows the Omarchy theme where it can read it, else a built-in dark theme.
    Use primary text for row titles, including those that open a reader. Show the link on hover
    for individually clickable titles. Reserve accent for actions, links and interaction feedback.
    Closed work uses a neutral tone. Blend secondary text toward the background, keeping at
    least 4.5:1 contrast on both the window and cards where the palette permits.
27. (agent call) Live updates: file changes under the watched repos redraw within one second. Herdr
    terminal state is read on a slow poll only while the window is visible.

Screen states and their words:

| Screen | State | Shows |
| --- | --- | --- |
| Any | Loading | "Reading tickets…" (only if reading takes over 200 ms) |
| Any | No repos configured or pending | "No repos yet. Run docket repo request in a checkout or edit <path>." |
| Tickets | Selected repo fails to read | `<repo> has been unreadable since <time>. <reason>. Run docket check in the repo for details.` |
| Board | Empty lane | Show zero in the legend and omit the lane. |
| Board | Blocked only, no matches | "Nothing is blocked." and **Clear filters** |
| Graph | Repo has no epics | "This repo has no epics. Tickets without a parent are on the Board." |
| Questions | None waiting | "Nothing is waiting on you. See Answered for past decisions." |
| Answered | No answers | "No answers yet. Questions you answer will appear here." |
| Answered | No matches | "No matching answers. Clear the search or choose All." |
| Questions | Answer recorded and sent | "Answered · sent to <asker>" |
| Questions | Answer recorded, send failed | "Answered · notice not delivered to <target>: <reason>. Saved on disk. Choose Resend to try again." |
| Decisions | No ticket selected | Show the selected decision tab. |
| Reader | Build document missing | `Could not read builds/<id>/<name>. Check that the file exists and is readable text.` |
| Reader | Ticket has no text | "This ticket has no text." |

### Cutover

28. (user) dotfiles, skills and docket cut over first: their git hooks call `docket check`, their agent
    instructions and the `foreman` skill's ticket section name `docket`, and the interim Herdr view and
    its stand-in scripts are deleted. Other repos keep foreman's ticket verbs until onboarded.
29. (agent call) Install is `cargo install` from the repo through a dotfiles task, with Rust pinned by
    mise. An Arch package is not part of this spec.
30. (agent call) Delivery order: core and command-line parity with the differential test; documents and
    `check`; questions; the window; cutover. Each stage is usable on its own.

31. (user, 2026-12-13) “what determines what you're working on moment-to-moment? I'd like to make sure docket can keep you fed with new work when you're idle”

    `ready` means unblocked, not approved. `ready --go` keeps only ready tickets the owner approved,
    sorted by priority then natural ID. A marked epic approves all descendants, including future
    children, except while parked (decision 36). Clearing a direct mark leaves inherited approval in force.
    `ls --json` and `show` report `go` for a direct mark or `go_from` for the granting epic.
    Approval marks on Board, Graph, List and Timeline mean approval, not readiness.
    The Board uses a check for either source. List distinguishes **Approved** for a direct mark
    from `Approved via <epic>` for inherited approval. Unapproved work has no check.
    In List, a green circle-check beside the state carries those words in its tooltip and accessible name.
    The tooltip opens to the left of the check, clear of the state and dates. The legend sits beside
    the count. Rows stay 44 px high. Hover or focus the epic name to replace it with the parent number
    and **Copy number**. Use a copy icon when space is tight. Only if both numbers and the icon cannot
    fit may the parent number and icon take the whole second line.
    PR #238 (docket-4kb.11) moved the approval state and **Approval** menu to the local ticket footer.
    It says **Approved**, `Approved through epic <id>`, **Not decided** or **Backlog**.
    Documents and closed tickets have no approval controls.
    Direct approval offers **Remove Go**, inherited approval offers **Approve separately**, and parked or
    unmarked work offers **Approve**. All but parked work offer **Move to Backlog**. Show the lock reason
    during builds or when build state is unknown. Use the same receipts as Work approvals and Backlog;
    separate grants and grants on epics with children still use direct approval without Undo. These window labels
    do not rename `docket go`, wire fields, navigation events or agent notices.

    The optional JSON field is `"go":{"by":"owner","at":"2026-12-13T01:02:03Z"}`. Both keys
    are required. Closing in the main checkout clears the direct mark (decision 36).
    Decision 33 supersedes ticket-file storage.

    The owner uses **Approval** or runs `docket go ID [--clear] --owner`. Like answering a
    question, this is an assertion, not authentication. The window acts as the owner, including
    `ui send go ID` and `ui send ungo ID` with that ticket open. Agents may exercise those
    actions only in scratch repos and must never grant or revoke real approval.

32. (user, 2026-12-13, question docket-q-933f289756e42b40) The role is `owner`. Question
    answers and reopens, go marks, local repo adds and build limits use `--owner`. The former flag still works
    with a warning. The former `by` value denotes the same role and becomes `owner` on the
    owner's migration. Reads never migrate files. Optional top-level `owner_name` in the
    window config changes only the displayed name, never the flag or stored role.

33. (owner, 2026-12-13, question docket-q-8c6ff43c6c158169) Tickets and notes
    live in Git. Decision 42 moves questions and steps out of the tracked tree. Go marks and
    the repo build limit live in `<git common dir>/docket/`. Derived data (indexes, caches)
    may use other storage later,
    but must be rebuildable and is never the source of truth.

    Owner steps are records: the instruction, next action and outcome must survive the
    session. Keep `steps/<id>.json` beside questions in the shared store (42).
    A request may stand alone or name any non-closed ticket.
    Open → Done or Cannot do (reason required) publishes before notifying the coordinator;
    Open → Withdrawn is for the asker and sends nothing. All three outcomes are final.
    Read each active `--waits-on owner` hold as a step keyed by ticket and hold timestamp.
    A hold targeting a question, step or pull request never adds a step. On resolution of an owner hold,
    save its history before retiring that exact hold under the shared writer lock. Until
    then it follows the hold rules in 33a. Steps never add to the Work approvals badge.

    (Owner choice docket-q-351032bf3c85f255.) For normal repos, docket-y88 put Inbox before Questions.
    Decisions shows Inbox, Questions,
    Your steps, Pull requests, Work approvals and Answered, in that order. Show the open step count on its
    tab when positive and include it in the project total (44). Watch-only repos show Pull requests at full
    width, with no Your steps tab or step count. Copy takes the optional command or path as text and briefly
    says Copied. Done and Cannot do (one-line reason, cancelable) use the owner path.
    Keep the ticket ID at the top right as instructions wrap. It opens the ticket, including
    for an owner hold. Omit the agent's next step when it only says `Resume <ticket>`
    for that ticket. Keep explicit follow-up instructions. Show explicit evidence and existing repo-relative files recognized by
    the question path rule as links. Use the document view beside the step, or in place of
    the list below 860px with Back to steps. Never launch an external opener for step links.
    Done stays one click. Each open local step has one checkbox before its heading, including steps with several actions. Click it or press Space or Enter while focused to do the same as Done. Tab visits the checkbox and action buttons in display order. Finished steps keep a noninteractive tick for Done and red text for Cannot do.
    Add result opens a cancelable field for a line or short paste;
    Done & send saves the result and completes the step. Show done (n) discloses one row
    per resolved step with outcome, optional result and local date.
    Cannot do shows the muted reason after the instruction, wrapping if needed. Instructions,
    agent next steps, commands and history are selectable; dragging never submits a response.
    An empty list says “Nothing needs you here.”

    `step show --json` includes `evidence` (a list of repo-relative paths or ticket IDs) and
    `result` (optional text, Done only). Missing fields on older records mean `[]` and `null`.
    Coordinators use `docket step create INSTRUCTION --then TEXT [--ticket ID] [--copy TEXT] [--evidence PATH_OR_ID]...`,
    optionally adding `--machine NAME` (label, not routing), `--report TEXT` and ordered
    `--action TEXT [--run COMMAND] --expect RESULT` groups. Each action needs exactly one
    expected result. Reject duplicate commands, orphan fields and mixing actions with `--copy`.
    Require nonempty single lines. New titles and action labels have a 120-character limit
    and cannot pack numbered actions into one line. Repeat `--note`, `--warning` and `--image`
    before the first action for the step or after an action for that group. Use same-origin
    immutable pr-assets PNG URLs as in design-approval.md (16 total). Store optional `details`
    with `machine`, `report`, `context` (notes, warnings, images) and ordered `actions`
    (action, run, expect, context); older records omit details and retain the old display.
    In Your steps, Show actions expands all actions inline. Keep warnings before commands,
    one Copy per command and the expected result immediately below it. Numbers indicate order,
    never completion. Images open the slideshow. Only whole-step responses change the outcome.

    Coordinators use `docket step list [--all] --json`, `docket step show ID` and, from the asking terminal,
    `docket step withdraw ID`. Only the owner uses `docket step done ID --owner [--result TEXT]` or
    `docket step cannot-do ID --reason TEXT --owner`. Resolve the configured repo's coordinator
    for each notice attempt. Send the ID and outcome pointer, plus the result only on a
    guarded send. Never send a Cannot do reason. The window's receipt table
    retries confirmed refusals, never uncertain sends. Failed delivery cannot undo a save.

    Exception for 22c: a watched approval is a durable audit record, not live steering or a
    rebuildable cache. It belongs outside Git. Read it again when listing pulls after restart.
    PR #174 (docket-of9) replaced the old `pulls/` records with `approvals/OWNER/REPO/NUMBER/HEAD.json`.
    For `watch`, start at the platform's docket data directory. For `repos`, start at `<git common dir>/docket/`.

    Worktrees share `go/<ticket-id>` (the JSON object above), `build-limit` (a nonnegative
    integer) and `work-branch` (one branch name). The global limit stays in user config. Unlike tracked files or a records branch,
    these files need no commit or sync, cannot block a fast-forward and survive ticket merges.
    They have no Git history and do not travel to another clone. Plain files keep this small
    store inspectable without a database dependency.

    Publish by atomic rename, clear by deletion. Stage the whole batch before publishing;
    roll back on failure. Undo checks timestamps. The open window watches the store and sends
    one wake for newly ready approved IDs per batch. `capacity` counts each distinct first
    ticket ID once. A grouped build counts against each repo represented by its IDs.
    The owner sets the global limit under **Set build limit**, **Build limit: N** or **Limit**.
    Zero pauses dispatch; clearing the limit
    restores the unset state. A repo cap can reduce capacity but never grants slots alone.
    Without a global limit `capacity --json` reports `status: "global limit unset"`,
    `limit: null`, `remaining: null` and `next: []` even if Herdr is unavailable.
    Readiness is unchanged. Main-checkout `check` warns, the window prompts the owner
    to set the limit, and Work approvals points waiting work to the build limit control.
    `check` rejects malformed files and warns on stale closed-ticket marks in every checkout.
    Readers skip marks for tickets absent from the checkout. Only the main checkout warns
    about them on `check`: a linked worktree may predate the ticket. `check --clean-go --owner`
    removes stale marks and marks for missing tickets in the main checkout. A linked worktree
    refuses cleanup even if there are no marks to delete. Legacy fields remain readable;
    `go --migrate --owner` copies them and lists files for PR cleanup. `migrated/<ticket-id>`
    remembers the consumed timestamp so a clear survives reading an old branch.

33a. (docket-b08) Pickup is a view, not another status. Work approvals and `ui state` (`pickup_by_repo`)
    show ready approvals and live builds for approved work. See decision 39 for the order
    shared with `stalled` and the evidence available to each reader.

    `docket hold ID --reason TEXT [--waits-on owner|ID|PULL_URL]` records a coordinator's statement,
    never approval. The shared `hold/<ticket-id>` file stores the reason, target (`rescope`
    by default), session address, UTC time and effective approval timestamp. `release ID`
    removes it, not Go. `hold --list --json` shows active holds. (docket-lpu)

    (docket-s1m) Refuse `owner` with exit 2 if the ticket already has an open question or
    step. Name the ask. Also refuse instructions beginning with waits, waiting, blocked or
    pending (case insensitive). The owner needs what to do and what to expect. Use `step
    create --copy` without a hold for a command to copy.

    (docket-axl) The open pull request is the only approval request. Refuse owner holds
    and step instructions asking to approve or merge a pull request, including numbered
    references. Keep existing steps. Accept a canonical GitHub pull URL as `waits_on`
    without fetching it. Report the URL in both lists and `pickup: held` on the Go queue.
    Only `pull show` sees explicit MERGED or CLOSED evidence. Apply that observation
    across both local scans in the resolved main checkout, skipping replacement holds
    and holds written during lookup. Cleanup never changes the pull verdict or output.
    Without that read, do not infer closure from approval, absence or elapsed time.

    `waits_on` may instead name an open question or step in a configured repo. Keep `reason`
    as the coordinator's note. Join `ask_text` (question title or step instruction) on read,
    never on disk. The list adds `other_open_ask` with one other open ask ID on the ticket,
    excluding the hold's own step or target. Omit absent fields. Do not migrate old holds.

    | Evidence | Action |
    | --- | --- |
    | Agent releases the hold | Remove immediately |
    | Held ticket closes | Remove after confirmation |
    | `pull show` observes the awaited pull merged or closed | Remove after confirmation |
    | Awaited ticket closes in a configured repo | Remove after confirmation |
    | Awaited question answered or withdrawn, or step done, cannot do or withdrawn | Remove after confirmation |
    | Owner marks the hold’s step Done or Cannot do | Save outcome, then remove immediately in the main checkout |
    | Owner revokes the Go identified by the stored timestamp | Remove after confirmation |
    | Anything else, including blocked, missing or unreadable tickets | Keep |

    Only the main checkout cleans up or warns about absent sources. Confirmation means the
    same cause on two consecutive full reads in one refresh: the initial snapshot and a fresh
    scan, checking the unchanged hold under the store lock. Each scan reads and validates all
    ticket files and joins steering. It must find both the held ticket and any ticket it awaits.
    Re-read external targets in their own checkout before locking the local store. A build
    hides the hold, not its record: if the ticket returns to open without closing, the hold
    applies again. A linked checkout may list a hold’s step but cannot resolve it.
    Keep all approved rows under “Approved”. A ticket waiting on a step retains its
    waiting-on-you state and links to that request in Your steps.
    For an installed trial, use `--waits-on owner` with the action and expected result as the reason.
    Show that instruction and the same step's Done and Cannot do controls in Approved and the ticket
    reader. Label the follow-up as the agent's next step. Count owner waits as blocked, not Ready
    or stale claims, in ticket views. Omit them from plain `ready` but include them in `ready --go`
    with `pickup: waiting_on_you` and `hold.reason`. Do not change Go or create a second request.

    Holds, open linked steps and questions, and branch pulls suppress ready notices, including catch-up.
    Step outcomes, like answers, notify immediately after publication, without waiting for a refresh.
    When the last condition ends, or an approval or dependency change makes work ready,
    the window records Seen. Only the next full ticket and Herdr read can settle it.
    If no files change, check for pending work every 15 seconds and force that read.
    Offer Settled IDs to the delivery receipt only while still open, ready, approved and
    unclaimed. Dispatch moves to Sent; proven refusal allows a scheduled retry. Drop
    withdrawn or claimed work. Repeat observations never send again within the same ready
    interval. A partial question, pull or route update cannot settle a new ID. Preserve startup
    baselines and defer sends while the first pull read is in flight. Wake receipts stay in
    memory. After `unclaimed_minutes` (top level in config.toml, default 10), show `!` and
    the last delivery address and local time, or explain why delivery is not known. The timer
    starts at approval on startup and at entry to unclaimed thereafter. Changing coordinator
    does not reset the timer.

    `ready --go --json` keeps ready semantics (no running builds), adds `pickup` and any
    active `hold`, and reports `pulls_checked` for the open pull listing. `capacity.next` takes only unclaimed
    `ready --go` IDs, in order, up to the free slots. `excluded` counts otherwise ready
    approvals by pickup (`held`, `in_review`, `waiting_on_you`, `building`, `waiting_for_slot`, plus
    `turn_ended`, `build_blocked`, `build_error` when nonzero). The latter three need
    coordinator attention, not a second dispatch. Show their labels on Board cards.
    The Board's Building lane groups claimed work, including **turn ended · awaiting
    coordinator**, while capacity counts only live turns, so the totals can differ.
    `map` marks Go work labelled `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling` or
    `wayfinder:task`: the owner's map session takes it, so it is never `unclaimed`, never in `capacity.next`,
    never a slot wait, and never a ready wake.
    Rank before filtering by status or type. Only `waiting_for_slot` adds `why` to
    `ready --go --json`: `limit_unset` without a global limit, otherwise `limit_reached`
    when the global or repo cap binds, including overflow behind higher-ranked IDs.
    Slot waits do not trigger unclaimed notices. Board counts them in Blocked.
    Without Herdr, `next` is empty and `excluded` is null. `ready --go` and `capacity`
    use the same open pull listing as `stalled`. A match on otherwise unclaimed work
    gives `in_review` before slot ranking, excluding it from `--unclaimed` and `next`.
    If the listing fails or is unavailable, use local evidence alone (`pulls_checked: false`).
    Plain `ready` lists unblocked tickets regardless of review, without a pickup label.

33b. (docket-sjo) A plan edge is a bare ID in `blocked_by` on the waiting ticket only.
    Local IDs stay local. For a different prefix, use the configured checkout lookup
    shared with ticket holds. Require a unique owner of the prefix. Do not follow
    paths supplied by ticket text or import foreign tickets into local lists.

    | Reachability | Status | Blocks | Check |
    | --- | --- | --- | --- |
    | Unique, readable | Closed | No | OK |
    | Unique, readable | Any other | Yes | OK |
    | Unique, readable | ID absent | Yes | Missing blocker |
    | Unconfigured, ambiguous or unreadable | Unknown | Yes | Report cause |

    Reject new unresolved edges and cycles. Check follows blocker edges across
    readable repos from any member of a cycle. An unresolved foreign edge does not
    prevent reading the ticket or removing the edge. JSON adds `foreign_blockers`
    keyed by ID with repo path, status and error, and `removed_blocker` on removal.
    The window uses the same readiness and settled notices as for local closes.
    Older builds reject the checkout as missing a blocker. Keep prefix assignments
    stable across machines: bare IDs do not identify a renamed or replaced repo.

34. (owner, question docket-q-a5a6dd151d31c9d0) On the Timeline, the owner may make three
    ticket edits: Still wanted adds a dated owner note, Move to Backlog parks the ticket and adds a
    dated owner note, and Close as stale closes with reason `stale` after confirmation. Open
    children or a live build prevent closure. These decisions belong in the ticket history,
    not live steering. Like answers, they stay uncommitted until the coordinator includes
    them in a pull request. While the window is open, Undo can restore the previous ticket
    bytes only if the saved content still matches. Ordinary triage Undo does not grant Go.
    The Approved section has a narrow exception for the same window’s withdrawal receipt (36).

    (owner, question docket-q-7e5469e8c004fb86) Timeline shows one card per open ticket,
    longest idle first within each project, with parked work last. Show title, number, state
    and effective idle time (e.g. `11d idle`); show age instead if idle time is unknown.
    Align the strips to one local calendar. The legend identifies creation, status since,
    last note, last commit and idle days. When several days share a column, its number is
    the newest day in it. Wheel over the numbers to zoom and drag to pan. Click a card to
    read the ticket. Hover or focus to reveal the existing triage actions. This is a view
    of current ticket facts, not a record of every change.

    (owner, question docket-q-b56ad8ff2b918ec6) Backlog uses the existing `deferred` value
    in ticket files and JSON. On Timeline or a legacy unmarked row in Work approvals, **Move to Backlog**
    asks for an optional single-line reason. Enter or **Park** saves the dated owner note. Escape cancels.
    Moving approved work to Backlog skips the prompt. Parked tickets stay out of Ready and Board lanes.
    Decision 36 (docket-s2p) added new Backlog tickets to Work approvals and split the fifth ticket tab into
    **New, not decided** then **Kept in Backlog** per project. Each group keeps the oldest dates first,
    with undated entries last.
    Open a title to read it and Close to return. In the kept group, offer **Use epic approval**
    only on non-epics with an approved ancestor epic. For an incomplete kept proposal, show
    the reason above the locked approval buttons. Either button asks the coordinator once per row and proposal gap set in the window.
    Report delivery only after confirmation. `show --json` exposes `proposal_complete` (boolean),
    independent of whether the owner has approved the work. For the [ticket form](work-approval.md),
    `show --json` also returns `visual` (`no`, `yes`, `specified`, or null for missing or malformed
    answers) and `visual_quote` (the `Specified` lines without `> `, joined by newlines, otherwise null).
    These fields do not change `ready --go --json`. Approve grants
    approval under the same store lock. One Undo checks the ticket bytes and any new mark’s
    timestamp before reversing both. Close as stale uses the same confirmation and guards
    as Timeline. CLI: `triage ID park --owner [--reason TEXT]`, `triage ID bring-back --owner`,
    `triage --backlog --json`. Unlike the tab, `ui state` keeps one date-ordered list of IDs
    per checkout in `backlog`. It reports counts by checkout in `backlog_by_repo`.

35. (owner, docket-dnc.37.20, amended by 43) For repos in `repos`, the status line focuses
    only the repo's own coordinator. After verifying no local session, offer
    Start there too. Work approvals rechecks before showing that same Start with the launcher name. Choose, Trouble, Offline
    and watch-only contacts retain their existing behavior. Use one request per main
    checkout. Recheck the route before invoking the configured launcher or `coordinator-start`
    on PATH. Start passes `--focus REPO`. Focus passes `--focus --expect ADDRESS REPO`
    and must never start a session, even if the address disappears. Show failures beside
    the control and use a fresh Herdr observation to restore available actions. See the
    README for launcher replies and deadlines.
37. (owner, docket-dnc.37.22, amended by 43) When no repo coordinator remains, check the newest finished
    `role=coordinator` at the main checkout. For exit 129 or 143 show **Coordinator ended**
    with relative time, retain any global fallback and notify once per terminal address
    per window. Never notify on an offline observation or when a live replacement exists.
    **Resume coordinator** passes `--focus REPO`. To start fresh instead, run the
    launcher with `--focus --fresh REPO` outside the window. The launcher owns resumption. Confirm the new address from
    its two-line resume reply in Herdr. Normal exits leave decision 35 unchanged.
    Prepend the running executable’s directory to the launcher’s PATH. Clear a failed
    Focus message on the next successful observation or action for that repo.

36. (owner, docket-dnc.45) An open ticket is either Go or in Backlog (`deferred` on disk).
    Backlog suspends inheritance. Otherwise direct Go wins over Go from the nearest marked
    epic. Resolve again after each edit in the current checkout. Automatic parking adds a
    dated `docket: Backlog:` note with the reason; it never grants approval.

    | Action | Result |
    | --- | --- |
    | Create, reopen, start or move | Keep direct Go or inherit Go if available. Otherwise park. Moving an already parked ticket does not reopen it. |
    | Clear Go, undo approval, close or change an epic | Recompute inheritance for affected open work. Park any tickets that lose their last approval. |
    | Still wanted | Record the note. No grant or reopening. |
    | Park | Backlog. Clear the direct mark. Inherited Go does not apply while parked. |
    | Approve | Grant direct approval, even when blocked or building. On Backlog, reopen and grant under one lock, including `go ID --owner`. |
    | Use epic approval | Inherit approval from an approved epic or stay in Backlog and explain why. |

    Closing in a linked worktree keeps the shared mark. `check` warns that it is stale there.
    Closing in the main checkout clears it. Only coordinators run
    `docket check --clean-closed ID`, in the main checkout once the ticket is closed there. Under the write and store locks, verify
    the named ticket is closed, then remove only its stale mark. No owner flag is needed.
    Repeating succeeds. Refuse a linked checkout, missing ticket or any non-closed status.
    Go marks are shared, but ticket files belong to one checkout. Run `go` (grant, clear or
    migrate), `check --clean-go --owner`, all owner `triage` edits and `park-unmarked` in the
    main checkout. From a linked worktree, exit 2 before writing anything and show the main
    checkout path and exact command to run there. Triage lists remain available everywhere.

    Importing older files can leave open tickets without Go. `check` warns for every such
    ticket, including epics. The coordinator runs `docket
    park-unmarked` per repo to park them with dated notes. Leave epics with open or in-progress
    children at the start of that sweep where they are. No automatic migration on read.
    In the main checkout, `check` warns for each finished epic awaiting closure:
    `epic X: all N tickets are closed; close it or add work`. Closing the last open
    descendant with `docket close` prints the same notice on stderr, leaving ticket JSON intact.
    `check` also names both ends of a closed ticket's still-open blocker edge. Graph and
    Board label the blocker **in review** without changing readiness or dispatch.

    `check` warns about a stored direct mark on a parked ticket. The owner removes it with
    `docket go ID --clear --owner` before editing. Never dispatch a parked ticket. Undo cannot
    park over a later mark. Only Undo on an Approved withdrawal receipt may restore the
    exact Go it removed. Use owner triage, not `update --status
    deferred`, to park directly marked work.

    See [Work approval](work-approval.md) for the filing rules and proposal cards.

    (docket-s2p) New is a subset of Backlog, not a third status. Filing without approval
    requests a decision. PR #236 (docket-4kb.10) replaced the separate waiting lists and reason
    preview with **Needs your decision**.
    New rows come first. Show the linked title, ID, **New** and an epic’s open descendant count.
    Open the title to read the full proposal. **Approve** grants direct approval on complete proposals.
    **Keep in Backlog** writes an owner and UTC
    timestamp to `<git common dir>/docket/kept/<id>` without changing the ticket or granting
    approval. Offer Undo for either action.

    The Backlog tab counts and shows all Backlog tickets. In each project show **New, not decided**
    above **Kept in Backlog**. Under All projects, keep actions and Undo bound to the row’s checkout.
    New rows offer the same decisions as Work approvals. In both lists **Approve epic + N** reopens
    the epic and its N eligible new descendants together under the epic’s approval. Say how many stay
    in Backlog when descendants are kept or ineligible. Refuse a changed selection or changed proposal.
    One Undo restores that set, never overwriting a separate decision or revoking a later dependency.
    Kept rows retain **Approve** and **Close as stale**.

    Without a keep record or conflicting Go mark, treat deferred tickets as new unless dated
    Notes show owner parking (`Backlog`, `Backlog: …`, `deferred`) or docket parking for Go
    removal, approval undo, parking an epic or `park-unmarked`. Creation, `Deferred by request`
    and ordinary edit notes do not count. Never migrate on read. Count New and legacy rows
    together on Work approvals and project badges (44). Notify the owner and coordinator once per project
    batch of arrivals, not on each refresh. New stays out of `ready --unmarked` and the queue.

    Finished epics awaiting closure (41) follow New. Show the closed count and **Close epic**.
    They count in **Needs your decision** but not in the tab or project badge.
    Deferred tickets never qualify as finished epics. Legacy unmarked work except epics with
    children comes last. `ready --unmarked` should be empty after migration. Put ready rows first,
    then the rest, newest first within each group with natural ID ties. Show blocker titles or Building.
    Legacy rows offer **Move to Backlog** and, for complete proposals, **Approve** below the answers.
    Put **Approve all ready** above the eligible legacy rows. Receipts and errors scroll with the list.
    Neither receipts nor approved work count toward the badge. Approval never overrides dependencies,
    live builds or pickup rules.

    PR #236 also replaced the single **Show** control with groups under **Approved** after the queue.
    Count every unfinished approved ticket once. Omit empty groups. **Waiting on you** links to
    the decision or step. Expand **In hand** rows for details and controls. Tickets waiting on
    the same blocker share a summary. **Stuck · nobody on it** shows the reason for each stall.
    Lock withdrawal controls during a build or when build state is unknown.
    **Remove Go** clears direct approval. Keep the ticket approved
    through another eligible epic, otherwise park it. Explain inherited-only approval instead
    of offering to remove it. **Move to Backlog** always parks, clearing any direct mark.
    Notify the coordinator on either action and Undo. Show the result and Undo at the top of the list.
    Only these two owner actions can restore their own withdrawn mark and ticket
    contents, while the receipt is current and no affected work has changed or started.

38. (owner, docket-dnc.37.23) A failed required check or merge conflict takes precedence over
    earlier approval in the row, without changing the approval. Conflicts win the label.
    Report both reasons if both apply. In tracked `docket.toml`, `advisory_checks`
    lists exact, case-sensitive check names (or status contexts). All other checks
    are required. Show failed checks and running advisory checks on the row and
    card with their effect on approval and a link to the run when available.
    Advisory checks never block approval or enter a fix request. On failure, ask
    the coordinator to file a ticket once per pull URL, head and check per window.
    Show confirmation only after delivery. Derive the row again on each listing:

    | State | Owner action and result |
    | --- | --- |
    | Mergeable, Pending or Draft | **Approve on Local** saves approval. No send-back. |
    | Checking design evidence | Wait for verification. |
    | Failing, Conflicts or MissingEvidence | **Send back** saves a request for a fix. |
    | SentBack | Show time and delivery. Send again only for an undelivered or unconfirmed notice. |
    | Approved | Keep the approval receipt unless the pull fails or conflicts. |

    PR #187 (docket-1cb) added missing design evidence as a reason to send back.
    PR #237 (docket-4kb.13) shortened the local card label. The menu still says **Send back for a fix**.
    SentBack requires the same pull URL and head and a current failure, conflict or evidence gap.
    A new failing head needs a new decision. Count rows awaiting action or evidence verification.
    Save before notifying the repo’s coordinator through the approval delivery path.
    The notice gives the repo, number, reason, short head and `docket pull sent-back URL`.
    No GitHub writes. No question, answer or approval evidence.

    Use the local data directory like watched approvals, in a separate `sent-back/`
    tree keyed by owner, repo, number and head. This keeps delivery receipts out of
    both Git and the merge guard. `docket pull sent-back [URL] [--json]` lists the
    records, including failed check names, conclusions and links, conflicting base,
    timestamp and latest delivery result. Retrying updates the same head’s record.

39. (docket-dnc.42) `docket stalled` is a read-only observation of every open non-epic
    ticket with direct or inherited Go. For each column take the first matching row with
    evidence available to that reader. A dash means continue. `ready --go` only returns
    otherwise ready tickets. Capacity applies the pickup column before filling slots.

    | Evidence for one ticket, in order | `stalled --json` `accounted.kind` and fields | `ready --go --json` `pickup` / window |
    | --- | --- | --- |
    | Running build (12), including a live terminal without status | `building`: terminal | omitted from ready; `building` in capacity and window |
    | Owner hold, even on `in_progress` or without Herdr | — | `waiting_on_you` with the instruction, not a stale claim |
    | Hold pointing to a question or step ID, including `in_progress` | `asked`: target ID if no direct ask | `waiting_on_you` with `hold.ask_text` |
    | No live build terminal and other `in_progress` with a hold or without Herdr | — | `building` fallback when shown |
    | Open question, then open owner step (including an active owner hold) | `asked`: id | `waiting_on_you` (`held` if also held for a ticket or re-scope) |
    | Re-scope hold without a wait target, strictly older than 60 minutes | `stalled`: ticket ID as root, why includes hold reason | `held` |
    | Other active hold (including re-scope at exactly 60 minutes) | `held`: reason | `held` |
    | Open pull naming the ID in head branch, title or body | `in_review`: pull number | window: `waiting_on_you` for a branch match; CLI: `in_review` without a build terminal |
    | Live build reporting `error` | `build_error`: terminal | `build_error` |
    | Live build reporting `blocked` | `build_blocked`: terminal | `build_blocked` |
    | Live build reporting `done` or `idle` | `turn_ended`: terminal | `turn_ended` |
    | Otherwise unclaimed ready approval outside `capacity.next` with known liveness | `waiting_for_slot`: why (`limit_unset` or `limit_reached`) | `waiting_for_slot` with the same `why` in JSON |
    | Otherwise unclaimed ready approval with a wayfinder label | `map`: `map` ID of the nearest `wayfinder:map` ancestor, or no ID | `map`; not a slot wait; no build |
    | All unfinished blockers have Go and are outside Backlog | `blocked_by`: ticket and reason | omitted from ready |
    | Otherwise | `stalled`: root cause ID and why | `unclaimed` if ready |

    A coordinator can stop while the owner decides on an open pull, even if the build
    terminal sits idle. In `ready --go` and `capacity` a pull alone cannot override
    terminal evidence. Use `stalled` for the stop decision.

    `turn_ended`, `build_blocked` and `build_error` count as stalled, not accounted for.
    Ignore closed blockers. Report a stalled Go ticket once, not again for each dependant.
    `blocked_by.ticket` names the first unfinished blocker; the window shows “Waiting on” with
    the blocker IDs and titles. Use the same rule for resolved foreign Go blockers. A blocker
    in Backlog or without Go stalls its direct dependant: name it in `root` and `why`.
    Never infer progress from a cycle, unknown edge or a stalled epic omitted from the report.
    Report unavailable terminal and pull reads in `skipped`; omit their evidence. JSON lists
    all Go work in `tickets`; human output lists only stalled work and a count. Success exits
    0 regardless of count. The window uses the same rule with its current observations.
    `stalled --json` also returns the coordinator board (docket-hp7.1). Lists are present even when empty:

    - `stale_holds`: `id`, `reason`, whole `age_minutes`. Only rescope ages out (>60 min).
      A different open ask (`other_open_ask`) or owner hold beside an open pull with no build terminal (confirmed by Herdr)
      (`pull_request_is_the_ask: true`) needs attention immediately.
    - `finished_epics`: `id`, `title`, direct `children` count; requires children and no open descendants.
    - `go_outside_queue`: `id`, `title`, `go: true`, `status`, `blocked_by`, `root`, `why`.
      Exclude inherited approvals, running builds and open work accounted as `blocked_by`.
    - `needs_design`: actionable `id`, `why` from ready Go pickups, excluding pending designs.
    - `needs_attention` and `skipped_builds`: stopped `id`, `kind`, `terminal`. The latter adds
      `reason` when pull evidence is unavailable. `skipped` remains the original list of notes.
    - `unreported`: `id`, `report` for stopped builds with a current local report, no live wait
      and no open pull on the loop branch. Null with `unreported_reason` when unknown (including
      absent Herdr or a parked repo); the reason is null on success. Never treat null as an empty list.
    - `board` is `work` for finished epics, design work, either stopped list, unclaimed Go
      pickups or ready open work outside the queue; otherwise `empty`. Check hidden approvals,
      stale holds and reports separately. Parked repos return an empty board.

    PR #236 (docket-4kb.10) moved **Stalled** into **Approved** as **Stuck · nobody on it** (36).
    Stalls do not affect the Work approvals badge or batch. The **N stalled** footer count
    appears only above zero. Hover for directions, not a link (docket-4kb.22).
    `ui state` reports `stalled` and `stalled_by_repo` by checkout.

40. (docket-dnc.37.4) Switching ticket tabs preserves the Graph epic and camera and
    Timeline’s scroll position and date range, including across a reload while hidden.
    Restore the epic by ID. If it disappeared, fit the default epic from decision 41.
    An explicit epic takes precedence. Clicking Graph while its graph is showing leaves
    the epic and camera alone. Reselecting Timeline resets it. Tab changes close readers.

41. (owner, docket-dnc.37.8, docket-dnc.37.24) With three or more Graph pages, clicking
    Graph opens the last focused epic in this repo. Otherwise use the first unfinished
    epic in map order (Active, Cross-blocked, Idle), or the first epic if all are finished.
    **Epic map** or Escape shows the tiles at the saved filter and scroll position.
    Escape from the map or clicking Graph without choosing a tile restores the same
    graph and camera. **Needs** trips take precedence on Escape (decision 45).
    Click a tile or press Enter or Space to fit its graph. Changing filters starts at the top.
    One or two pages still open on the first page (unfinished first), with arrows for two.
    For those smaller repos, switching tabs preserves the map when open; clicking Graph
    again on the map resets it to All at the top.

    Count direct children, as in Graph. An epic with children belongs to **Finished**
    only when every descendant is closed. Backlog and open sub-epics still count as work,
    even if the sub-epic itself is finished. A childless epic is not finished.
    For an open epic in this group, Board, Graph and Work approvals show **Finished**, the closed count
    and **Close epic**. Confirm in place and check the descendants again before writing.
    Undo reopens without restoring revoked Go; without inherited Go the epic returns to Backlog.
    This owner action has no agent command. Keep the existing ticket statuses and file format.
    Already closed epics show just the name and total.
    Otherwise any building, ready or Go child means **Active**, even with an outside blocker.
    Count Go once per open child, direct or inherited (decision 36). Of the rest, an open
    child waiting on an unresolved ticket in another epic means **Cross-blocked**;
    otherwise **Idle**. Only Active dots pulse, respecting reduced motion. The map's
    preview, **Approve N** and Undo cover all Graph pages regardless of the filter.
    Confirm the save with **Approved N**.
    `ui state` reports `graph_mode`, `graph_filter`, `map_scroll` and the focused `epic`
    (null on the map). `ui send graph map [FILTER]` and `ui send graph focus ID` change them.

42. (owner, 2026-12-14, docket-q-8180f93acef67b81) Keep decisions outside the tracked tree.
    The coordinator chose `<git common dir>/docket/` alongside Go and holds rather than
    the user data folder. Git already identifies the clone across worktrees without a
    checkout path mapping.
    Keep the ask, evidence, answers and history together in `questions/<id>.md`, and each
    request and outcome together in `steps/<id>.json`. Writers serialize on the main checkout
    lock and publish each complete file atomically. Ticket status and notes stay tracked,
    including reopening a Backlog ticket when marking it Go.

    Read local first by ID. Only absence permits fallback to the main checkout's old file.
    An unreadable or corrupt local decision is an error, never permission to use an old approval.
    `docket copy-records` copies missing records without editing either existing copy.
    `docket check` checks local ticket references against the main checkout. Go migration
    and suppression remain as in 33. No coordinator commit or records branch is needed.
    A fast-forward cannot overwrite a local answer. The cost is no Git history or automatic
    backup: deleting the clone loses its records. Other clones and machines see only any
    surviving legacy files, which may be stale. Cross-machine sync is follow-up work.

43. (owner, docket-dnc.43) A terminal has at most one coordinator role. The global
    coordinator owns no repo, including Docket. Its absence is a warning, not a block.

    | Role | Required live label | Responsibility |
    | --- | --- | --- |
    | Global (one per window) | `role=global-coordinator`, outside configured repos | For repos without a coordinator, report the gap and merge only owner-approved PRs. Skills enforce that policy, not Docket. |
    | Repo (zero or one per main checkout) | `role=coordinator` inside the checkout | Receive this repo's notices. |

    For one release only, try `coordinator` or `[coordinators]` for the corresponding
    missing label. Warn in the window and `check`. Refuse conflicting roles by address.
    An unlabelled agent is not automatically adopted. Only **Use this one** in Work approvals
    changes a label. A covered notice says the repo has no coordinator. Without a
    destination keep the usual undelivered receipt.

    (docket-v4f) If exactly one terminal labeled `role=coordinator` in the checkout
    cannot receive notices, route them to the reachable global coordinator. The checkout
    entry in `docket coordinator --json` has `source: covered`, `global_address` and
    a `warning` string, never `address`. The warning names the terminal and asks to
    remove its label. Show it in `docket coordinator`, the window's coordinator line
    and `docket check` for that repo. Without a reachable global, keep `unreachable`.
    Conflicts and multiple labels still block fallback. Parking takes precedence.

    (docket-phy) Show one coordinator line in the footer, including on Work approvals. The project
    picker selects the scope. Never offer a global launch alongside a project action.

    | Scope and status | Footer | Only action |
    | --- | --- | --- |
    | Project, own | Coordinator: NAME or NAME | Focus |
    | Project, uncovered | No coordinator | Start coordinator |
    | Project, ended | Coordinator ended AGE ago, with global fallback if present | Resume coordinator |
    | Project, covered | Global coordinator ADDRESS covers REPO | Start coordinator for this project |
    | Covered with dead label | Same line plus the terminal and label to remove | Start coordinator for this project |
    | Parked | REPO · Parked | None |
    | Choose / trouble / offline | Choose in Work approvals / show failure / wait for Herdr | None in footer |
    | All projects, present / missing / ended | Global address / no global coordinator / global coordinator ended | Focus / Start / Resume respectively |
    | All projects, several / offline | Conflict and label to remove / Herdr offline | None |

    PR #245 (docket-4kb.15) replaced clicking the name with **Focus**. Compact footers shorten
    **Start coordinator** and **Resume coordinator** to **Start** and **Resume**.
    Watch-only projects keep the read-only contact. Missing launchers show setup help. Both machines refuse further clicks while
    Starting or Focusing. Only global actions pass `--global`, never with a repo path.
    See README for the launcher and JSON contracts.

44. (docket-dnc.37.5) The picker starts with All projects, then pinned projects,
    then the rest. Each group sorts by name. Filter by name, move with ↑ and ↓,
    choose with Enter and cancel with Escape. Pins use checkout paths
    in window state, not repo files or config. PR #244 (docket-4kb.14) replaced direct buttons
    with project tabs and a **Projects** button. With up to five projects, show as many active
    tabs as fit. Above five, give priority
    to two other pins below 860 logical pixels and four otherwise. All pins remain in the picker.

    (docket-av0) Project buttons, shortcuts and picker rows show one **needs you**
    number: waiting Questions + open Your steps + Pull requests awaiting action +
    Work approvals (New and legacy unmarked rows). Sum before capping. Hide zero; show 9+ above
    nine. No count for parked projects. Watch-only counts pulls only. All projects
    in the picker sums all four queues across active projects.

    Click a local project's number to reveal Decisions, even from Tickets alone.
    Open waiting pulls first, otherwise questions, steps, then Work approvals. Clicking the name
    still switches projects normally. Decisions and Show decisions use one total;
    labelled tabs show the breakdown in plain numbers. Answered never adds to it.

    The window uses Omarchy colours and Herdr-style status marks. Keep a word or
    shape with each signal. Ticket and pull cards keep a 3 px stripe. The active
    tab joins the sheet; decision tabs use a selected fill. Counts share one role.

    | Omarchy source | Meaning | Uses |
    | --- | --- | --- |
    | Orange | Needs you | Counts, waiting decisions, warnings and idle time |
    | Yellow | Working | Building, pending checks and retries |
    | Green | Ready | Ready, mergeable, connected and added lines |
    | Red | Stopped | Blocked, failed, conflicts, sent back, errors and removed lines |
    | Foreground blend | Finished | Closed, approved, delivered and completed progress |
    | Muted | Parked | Backlog, draft and inactive work |
    | Accent | Action | Links, primary buttons, focus, selected filters and recommendations |
    | Cyan | Identity | Project initial |

    (docket-dnc.37.25) Above five projects, show the same total on shortcuts.
    After pins, show other projects with work waiting, highest total first, then
    by name. Reserve space for the current tab. Fit whole
    shortcuts on one line. If any waiting projects do not fit, reserve one
    “+N more need you” button. N counts projects, not tasks. It opens the picker
    with those projects first; the regular picker keeps its usual order.

    | Scope | Choose All projects | Choose a project |
    | --- | --- | --- |
    | Project | Save both views and combine both panes | Switch projects |
    | All projects | Keep the current view | Restore the saved view, then switch |

    All projects (docket-dnc.37.26) groups tickets by project in picker order.
    Head each section with its name and count. Omit empty sections. Board shows
    lanes or, from three epic pages, tiles per project. List and Backlog each use
    one scrolling list. Timeline shares one date scale. Unlike decision 41, Graph
    opens on grouped epic tiles. A tile opens that epic’s graph. Ticket actions
    use the ticket’s checkout, not the last project selected in the picker.

    Inbox lists messages newest first. Questions sorts by creation time, oldest first,
    then checkout path and question ID. PR #246 (docket-4kb.21) replaced one oldest-first pull list
    with the same order for one project and All projects. Show approvals first, other actions
    next and waiting pulls last. Within each group sort oldest first, then by checkout path
    and pull number. While the pointer or keyboard focus is inside the list, keep existing
    rows in place and append arrivals. Card contents still update.
    Each row names its project. Bind a question to its checkout and ID, a pull to
    its checkout and URL. Use the same receipts and delivery as a project view.
    Reading a decision never switches tickets. All projects shows all six tabs (docket-y88).
    Your steps, Work approvals and Answered each list active projects with items
    in picker order. Each button shows the project mark, name and counts. Choose
    one to switch both panes to that project and keep the tab and split. Back
    returns to the list. If there are no items, the tab says so.

    Decisions counts waiting questions, open steps, actionable pull requests and
    pending approvals. Work approvals also lists approved work, and Answered
    counts past answers. Neither approved work nor past answers add to the pending total.
    Inbox also keeps its unread count separate. Switching projects
    closes the previous reading without an overlay; returning normally restores
    the project's tab, card, scroll and unsent answer.

45. (docket-dnc.37.9) An epic lists each unresolved outside ticket once, in first-seen
    order across its open children. Skip local chain edges. Keep decision 41's precedence:
    Active tiles can also say **Needs**. Show the first epic name (ticket ID if no epic)
    and **+N** to expand the full list in the tile. Focus shows the list above the chain.
    Prefix another project's blocker with the repo name. Only local epics with a Graph
    page are links. The owner switches projects manually.

    From Map or Focus, follow a link to highlight and reveal its tile if the current filter
    includes it. Otherwise focus its graph. **Back to …** or Escape restores the source
    view, expanded list, filter and scroll. A new filter starts a new trip at the top.
    `ui state` adds `graph_blockers` by epic ID and `graph_highlight`. Use
    `ui send graph follow EPIC BLOCKER` with the waiting epic and blocking ticket IDs,
    then `ui send graph back` to return.

46. (docket-dnc.37.10, docket-dnc.37.24) Board and Graph share the focused epic,
    map filter and map scroll, not the opening view. Count Graph pages, not the extra
    Board tile: with three or more, Board opens on the map and Graph on a graph.
    Returning to Board restores its map or focused rows for the shared epic. Clicking
    Board again resets its map to All at the top. With fewer pages Board still opens
    with all unfinished rows and a finished-project summary.

    (docket-phy) The selected tab names the Board. Keep the map return and filters,
    but no repeated heading. In the rows view, show zero counts in the legend without
    reserving columns for lanes empty across the filtered board. At 658 × 689 the first
    card starts in the top third in the normal single-project view.

    (docket-4kb.4) The Board map shows one epic per row, with its number and aligned
    state counts. Graph keeps its grid. In the ticket view, stack cards by state across
    epics, keeping each epic's order within a lane. Show the ticket number, the List's
    green circle-check for approval, the wrapping title and any dependency or wait detail.
    Tab moves between cards; Enter or Space opens the focused ticket. **Show Done**
    adds a lane with the existing recent closures and per-epic **View all** links.
    Keep a single active epic's clickable progress header above the lanes. With multiple
    rows, put the active epic links below the finished summary instead.

    Board tiles use Graph groups and progress, but count only Board cards in Blocked,
    Ready, Building and Done order. Parked children contribute to progress, not lanes.
    Omit empty lane grids and omit the Done count when it differs from closed children.
    Fill the Board bar by the fraction done, not by lane. Keep finished open epics visible
    for closure (decision 41). Under **Outside epics**, group tickets without an active
    epic in one **No epic** tile (`@none` in the control interface). Apply the same filters but never
    count that tile as a finished epic. Below it, show up to three in-flight tickets as
    separate tiles, **Needs you** first (owner questions, steps or holds), then **Building**,
    then **In review** (open pull requests). Show the title and ID on the left and state
    on the right. Each tile opens its ticket. If more than three qualify, **View all N in
    flight** opens List. Never name Done or Backlog tickets here. No epic has no Graph page;
    switching to Graph there uses decision 41 for three or more pages and the map
    for fewer. Focus shows just the chosen project's
    Board, including its lane totals, filters and **View all** links. **Epic map** or
    Escape returns. Board accepts the same `ui send graph map` and `graph focus` commands
    and reports `graph_mode`, `graph_filter`, `map_scroll` and `epic` as in decision 41.

    **Needs** and **Back to …** stay on Graph. After following a link, Board shows
    the highlighted tile or the focused destination's rows. Switching straight back
    to Graph preserves the trip. Opening a tile, returning to the map or changing
    the filter on either tab ends the trip.

47. (docket-rrk, docket-u0k) The coordinator publishes window ticket edits in a records
    pull request into the integration branch. At every wake, run `docket check`. From any
    worktree it warns once per ticket in the main checkout whose file differs from HEAD
    or is new and whose last modification was more than 24 hours ago. The warning names
    the ticket, gives its age and calls for a records pull request. It changes neither
    `valid` nor the exit code.

**Window history (docket-7um).** Mouse Back and Forward and Alt+Left and Alt+Right
share one history across both panes. Changing project scope (including All projects),
tab, epic map filter, focused epic, ticket, question or drawer document adds one
visit. A single click that changes several of these still adds only one visit.
Returning to the map is a visit too. Reselecting the same place adds none.
Scroll, pan, zoom and search text belong to the visit, not separate steps.
A new visit after Back drops the forward branch. Skip unavailable destinations;
never repeat a write when travelling.

### Remote machines (docket-4bo)

See [Remote machines in one window](remote.md) for the owner decisions and open
proposals about switching machines, reading snapshots and acting through Herdr.

48. (owner, docket-mko, 2026-12-14) Only the owner can park a project or bring it
    back, from the picker or with `park --owner` and `unpark --owner`. Store parked
    main checkouts in user config. Keep pins, tickets, questions and Go marks intact.
    Parked projects open from the Parked group but leave the top bar, badge totals,
    overflow and both All projects panes. Exception: keep their labelled pull requests
    on Pull requests. Suppress notices, coordinator warnings and stalled reports.
    Parking takes precedence over all coordinator routes (`source: parked`, no address).
    Offer no work in capacity. Leave running builds alone and count their slots.
    Bringing a project back restores normal routing, visibility and eligibility.

## Acceptance checks

1. Differential, over every ticket in the seven existing repos (943 at the time of writing): `docket show
   --json` equals foreman's output for each, and `docket ls`, `ready` and `tree` equal foreman's, except
   for the listed fixes, each of which has its own test showing old and new behaviour.
2. Round trip: rewriting every ticket that is already in canonical form produces a byte-identical file.
3. Speed, release build, on this machine: any read command over the largest repo finishes in under 30 ms
   (baseline: foreman, about 276 ms); `docket check` over the largest repo in under 100 ms.
4. With Herdr stopped or `hc` removed from the path, every command still works and `graph` reports
   `in_progress` tickets as building.
5. `docket check` refuses a new Markdown file outside the layout and names the `docket doc path` command
   for it; it accepts one inside the layout.
6. Questions: an agent session runs `question new` then `question wait`; the owner answers on the card; `wait`
   prints the answer and exits 0; the file shows the answer and the history entry; the asker's terminal
   received the message. Repeated with the asker's terminal gone: the answer is recorded, the card says
   not delivered, `wait` (run again) returns the answer.
7. Every rule under the question state table has a test, including: an agent-invoked `answer` is refused
   unless run from the window or with the owner's explicit flag; a withdrawn question refuses an answer.
8. The window on the real dotfiles and skills repos: check the two panes and reader
   (docket-dnc.37.3 replaced the prototype's three screens and drawer). Check that no edge
   crosses a card in the largest epic's graph, pan and zoom work, and a ticket file
   edited on disk appears changed within one second.
9. Idle cost with the window open and nothing changing: under 1% of one core, measured over a minute.
   Memory is measured and reported.
10. Guardrails: the gate commands pass; a deliberate `unwrap()` in a scratch branch fails the gate; an
    agent commit that edits the lint configuration is refused by the hook.
11. After cutover: a commit in dotfiles runs `docket check`; no skill or agent instruction in the three
    repos names a foreman command; the interim Herdr view is gone.

## Verification plan

- Seam 1, the command line as a subprocess: the differential test against foreman, round-trip and
  snapshot tests of output, timing. This is the main seam.
- Seam 2, the core library: property tests for the file format (parse then write then parse), graph
  layering and routing invariants (no edge crosses a card, one track per bundle), and the transition
  tables.
- Seam 3, the window: its state table tested without a window; the drawn result checked by the owner against
  the prototype, since an agent cannot safely screenshot a native window. A headless render to an image
  is used if GPUI supports it.
- Seam 4, end to end in Herdr: the question round trip in check 6, run by a coordinator with the owner.
- Mutation testing on the core at the end of each stage.

## Ask-first boundaries

- Any change to the ticket file format beyond `stage` and retiring legacy `go`.
- Adding a dependency that brings a database, an async runtime in the core, or a network client.
- Loosening any lint, or editing the lint configuration.
- Cutting over a repo other than dotfiles, skills and docket, or removing foreman's ticket verbs anywhere.
- The merge-blocking hook rule (decision 21) going live.
- Idle cost or memory far outside check 9, or GPUI forcing a toolkit change.
- Any write from the window other than answering a question.

## Left to the builder

- Crate layout, error types and the choice of argument parser and Markdown parser, within the guardrails.
- The exact question id scheme and frontmatter key names, within decision 17.
- How "run by the owner" is told apart from "run by an agent" for `question answer`.
- Text output format on a terminal.
- The config file's name and location, following platform convention.
- Whether graph layout is recomputed on every change or cached.
