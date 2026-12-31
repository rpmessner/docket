# Remote machines in one window

> Retired by `docket-tec` and `docket-v33`. This spec records the former design, not current commands.

Decisions from docket-4bo.9 and docket-4bo.10. Plain decision numbers refer to
the [main spec](docket.md). The overview and question actions below ship together.
Owner actions, detail reads and notices below describe later slices.

## Goal

Switch from Local to `work_mac`, read a question with its evidence and answer it
where the asker is working. Switch back without changing the local checkout.
If the link drops after a click, find out what happened without answering twice.

## Why

In the trial the owner saw a pull request and couldn't tell which machine it
came from. An empty Go tab looked broken. The owner accepted the speed of the
read-only prototype, not its presentation (docket-4bo.6, docket-q-efd827b9e63f5fab).

## Decisions

### Which machine am I using?

R1. (owner, docket-q-e4e5f45593b17cce, amended by docket-q-f1f1e34ad90f242f
and docket-q-1a1ce4395d842616) One window runs where the owner sits. A top-level
switch selects Local or one of Herdr's machines. This replaces side-by-side windows.
The destination is full window parity. Only Herdr machine connections reach the
far machine. Both machines run Herdr and docket. The far side needs the command
line, not a window (docket-4bo.5).

R2. (owner, docket-4bo.8, docket-q-7b6673d4b17c9b87) Use Herdr's machine name
for `docket ui --machine NAME`, the remote title and the top bar. Local needs no
extra title suffix. Each machine has its own saved view and pinned projects.

R3. (owner, docket-q-093a04d915b62a91) Start on Local unless `--machine` selects the initial
session. Keep the switch available either way. List configured names from
`hc machine ls --json`, including offline machines. Show an unknown name as
unavailable, never as Local. Save the departing session's two panes, card, draft,
scroll, split, history and pins. Restore the destination's own state. Back and
Forward stay there. A switch never submits a form or redirects a pending click.

With Herdr available, put **+** outside the machine scroller. Open an inline
row for name and SSH address. Ask Herdr to add the route without installing
or prompting, then read the directory again even on timeout or refusal.
Confirm only a newly connected matching name. Keep both fields on failure,
show any retained route and explain how to log in when needed. Adding never
changes the selection. Herdr owns the list (docket-khr).

Key sessions by Herdr core ID and session, not alias. Give Local a separate key.
Within a session use checkout identity plus record ID or pull URL. A rename keeps
the view. A replacement under the same name can't inherit data, drafts or sends.
Until identity is certain, show the connection problem instead of cached content.
Tag window control state, events and desktop alerts with the machine. Refuse
unqualified remote control writes and stale control targets. Keep local controls
compatible. The machine switch stays visible even with no projects.

R4. (owner trial, docket-4bo.6 and docket-4bo.9; decisions 22c, 33, 42, 44)
A GitHub pull is the same pull wherever the same URL is visible. Config, access
and read times can yield different lists. Approve records a decision only in the
window running on the machine that holds it. From here, inspect the far card,
load images on demand and Send back there. Open the window on work_mac to approve.
Neither action reviews nor merges on GitHub. Questions, answers,
steps, holds, Go marks and repo limits belong to that clone, shared across its
worktrees. The global limit belongs to that machine. Ticket files can differ
between checkouts. All projects means projects on the selected machine.

R5. (owner, docket-q-093a04d915b62a91) Keep the switch visible at the far left
of the top bar. Put the selected name before the project picker on
every screen, including readers, full-width views and error pages. At narrow
widths, drop shortcuts before hiding the name. Keep decision 44's picker order,
counts and overflow within the machine. Give each decision row, detail and
confirmation a `machine · project` label. Label each pull `GitHub · #number`
and its receipt or label `Approved on work_mac` or `Read only on work_mac`.
Never offer an active far Approve button.
Use Local in the same places. Distinguish global from project limits by name.

Use these messages only after a successful read. Substitute the selected machine
for M. Keep the project heading. For a filter with no matches say "No matches.
Clear filters." Never replace an unreadable list with a zero badge.

| Screen or region | Empty state |
| --- | --- |
| Project picker / All projects | "No projects configured on M." If config is missing, say "Set up docket on M in the checkout." Show `docket repo add --owner`. |
| Repo requests | Hide the Review button when none are pending. If an open request disappears, say "This request is no longer pending on M." |
| Board / List | "No tickets on this board on M." / "No tickets on M." |
| Graph / epic map | "No tickets to graph on M." / "No epics on M." |
| Timeline / Backlog | "No open work on the timeline on M." / "Nothing in Backlog on M." |
| Ticket reader / documents / evidence | "Select a ticket on M." / "No documents for this ticket." / "No evidence attached." A missing target says "Unavailable on M" with the reason. |
| Questions | "No questions waiting for you on M." Keep set-aside cards visible. |
| Your steps | "Nothing needs you here." Keep M above the list and retain completed history. |
| Pull requests | "No open GitHub pull requests for this selection on M." Keep the watch-only caption and full-width layout of 22c. |
| Go decisions | "No tickets need a Go decision on M. Questions are on the Questions tab." The count excludes approved work. |
| Go, Approved | "No approved work on M. Go marks stay on each machine." Otherwise show the approved rows even with zero decisions. |
| Answered | "No answers recorded on M." If only approvals are hidden, offer "Show approvals" instead. |
| Builds / coordinator | "No builds running on M." / "No coordinator running on M." Show coverage or ended state instead where applicable. Unknown is not zero. |

In All projects, keep project names on grouped tickets and individual decisions.
For Your steps, Go and Answered say "Choose a project on M" (44). For a failed
source say "Couldn't read [source] on M: [reason]. Retry." Show the last good
rows with their age if available. No local fallback, even for GitHub.

### Refresh and loss of contact

R6. (owner, docket-4bo.3, docket-q-85ac577e6ae27b2f; docket-4bo.4,
docket-q-b1c170c06867fe20; docket-4bo.7) Ask for a snapshot on a timer and
after each action. Use bounded commands, not a far process pushing updates.
Offline, show the last snapshot with its age and disable actions. Show when
contact ended and offer Retry. Refresh before accepting another decision.
The window never starts the far Herdr.

R7. (owner, docket-q-1601096354ca1efa) Show how much work waits on each visited
machine in the switch. Start with the trial's ten seconds after each read
and a 15-second read deadline. Poll each visited machine while the window is open
so its notices still work. Refresh immediately on selection, return from sleep,
manual Refresh and action completion. Keep one read in flight per machine.
Navigation, typing and scrolling use memory while a worker reads. Keep snapshots
in memory only. After a restart load drafts and unresolved sends, not old rows.
Measure age since local receipt, not by subtracting clocks on different machines.

Both tables below describe pure transitions. The window runs the listed effects
and feeds results back as events. Unlisted pairs and failed guards keep state,
refuse clicks with the reason and ignore obsolete events. Start each link in
Not connected with no snapshot. Check Herdr before issuing a command.

| From | Event and guard | To | Effects |
| --- | --- | --- | --- |
| Any | Herdr missing, connecting, unreachable, needs login or identity lost | Not connected | Invalidate pending reads. Show "Not connected to M since [time] · Retry" and the reason. Use Herdr's since time or first observed loss. For login, direct the owner to Herdr. |
| Any except Refreshing | Refresh due, Retry or link returns; Herdr connected | Refreshing | Request a snapshot. Say "Reading M…" on first load, otherwise show age and "Refreshing". |
| Refreshing | Another refresh requested | Refreshing | Combine requests. If a write overtook this read, discard it and read again after the write. |
| Refreshing | Current, compatible snapshot | Connected | Install successful sections, report failures separately, reconcile action IDs and schedule the timer. |
| Refreshing | Timeout, malformed or incomplete reply, Herdr still connected | Stale | Keep last good data. Show age or "No snapshot yet", reason and Retry. Schedule the timer. |
| Refreshing | Confirmed command missing or incompatible protocol | Far docket missing or too old | Say "Install docket on M" or "Update docket on M" and offer Retry. Don't install it here. |
| Connected | Wake after a missed refresh | Stale | Disable actions and request a refresh now. |
| Not connected | Retry or timer, still down | Not connected | Recheck the machine list only. Keep the original loss time. |

Observe Herdr for recovery while disconnected. Retry rechecks prerequisites,
never a write. Only Connected permits a new send, and only with fresh data for
all of its inputs. A section failure disables dependent controls until success.
A config error names the problem instead of implying an empty setup. Ignore
results for a superseded read generation. A result for an inactive machine can
update only that machine. Keep Local independent of this table.

### What happened to my click?

R8. (owner, docket-4bo.3 and docket-q-b1c170c06867fe20) One command per owner
action carries its own ID and the version the owner reviewed. The far docket
refuses a repeat. A typed answer survives disconnection and restart on the
sitting machine. Never resend automatically. Read the far record on return.
Show a late confirmation with the far time. If the action isn't there, offer
Send again. Show a changed question again before accepting a new answer.

R9. (accepted as drafted, 2026-12-14) Keep drafts and pending requests in private local
state outside Git. Save edits as typed. Pin the reviewed version when the owner
starts deciding. Never update that version behind a draft. Before dispatch,
persist the ID and exact request. If saving fails, keep the draft visible, warn
and don't send. Keep one pending decision per target, including overlapping batches.

| From | Event and guard | To | Effects |
| --- | --- | --- | --- |
| Draft | Edit, switch or lose contact | Draft | Save locally, including choices and text. Never queue an automatic send. |
| Draft | Owner submits, current version and send allowed | Sent | Assign an ID, persist, disable repeat clicks and issue one command. One-click actions start with a draft of the displayed choice. |
| Draft | Refresh changes the reviewed record | Changed underneath | Preserve text and show what changed. |
| Sent | Link loss, deadline, pending or invalid reply, or restart before durable confirmation | Not confirmed | Show "Sent, not confirmed". Ask for the ID on the next snapshot. |
| Sent or Not confirmed | Matching committed result, including late or repeated reply | Confirmed | Show far time and separate notice status. Clear the matching draft. Refresh. |
| Sent or Not confirmed | Definitive refusal without change | Refused | Show the reason, keep the draft and refresh. |
| Sent or Not confirmed | Far side rejects a stale version | Changed underneath | Fetch current record and show it beside the draft. |
| Not confirmed | Lookup pending, unavailable or inconclusive | Not confirmed | Keep checking on refresh. No send. |
| Not confirmed | Authoritative absence, same reviewed version | Not confirmed | Offer Send again. |
| Not confirmed | Owner clicks Send again after that check, send allowed | Sent | Send the identical request with the same ID. |
| Not confirmed | Authoritative absence, target changed or gone | Not confirmed | Show the change. Ask the far docket to retire the old ID (R12). Block resubmission until it replies. |
| Changed underneath or Refused | Owner reviews a fresh, eligible target | Draft | Permit editing and a new submission with a new ID. If gone or final, keep text for copying only. |
| Confirmed | More replies or reconnect | Confirmed | Never reapply. A later record change updates the view, not this receipt. |

Schedule the R6 read after every attempt, including uncertain ones, as soon as
connected. Keep unresolved receipts accessible even when the row leaves its list.
A saved answer with a failed terminal notice is confirmed. Resend notice never
writes the answer again. A later Undo or Change answer is a new decision.

### Far command contract

R10. (transport facts in docket-4bo.1 and .2) **Overview, question and step lookups, v1**

Install the command line on the far machine from the same revision with
`cargo run --locked -p docket-cli --no-default-features -- install --no-default-features`.
On that machine, the owner runs `docket repo add --owner` in each checkout
and configures GitHub access. The sitting window runs
`hc exec --on NAME --json --timeout 15 -i -- docket remote snapshot --json`.
The three commands accept one JSON object on stdin, up to 1,048,576 bytes:

```json
{"v":1,"read":"overview","lookup":[]}
```

Example reply for one project with no decisions or open pulls:

```json
{"v":1,"store":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","receipts":[],"as_of":"2026-12-14T15:00:00Z","config":"ok","reason":null,"projects":[{"key":"/projects/demo","name":"demo","kind":"repos","sections":{"questions":{"as_of":"2026-12-14T15:00:00Z","rows":[],"error":null},"steps":{"as_of":"2026-12-14T15:00:00Z","rows":[],"error":null},"step_versions":{},"go":{"as_of":"2026-12-14T15:00:00Z","rows":[],"error":null},"pulls":{"as_of":"2026-12-14T15:00:00Z","rows":[],"error":null}}}],"next":null}
```

`config` is `ok`, `missing` or `error` (with `reason`). The project key is the
expanded configured checkout path, opaque to the window. Configured repos precede
watch-only checkouts (`kind: watch`, empty ticket sections). A failed section has
`rows: null` and a nonempty `error`. Times are UTC; displayed ages use local receipt.

- `questions` and `steps` carry the serialized question and owner step records.
  Each question also has `version` (SHA-256 of its complete serialized record).
  Its `id` is the action target. A history entry written remotely has `remote_id`;
  update all readers of that checkout before the first answer. The Questions count
  includes open and set-aside cards. Answered cards allow Change answer.
- `steps.rows` includes open steps and history. `sections.step_versions` maps
  each step ID to the SHA-256 of its serialized record, including the creation
  time of a hold step. An empty map means no steps. A missing map means
  “Update docket on <machine> to see steps”. A remote outcome adds `remote_id`
  to the stored step. Upgrade all readers of the checkout before first use.
- `global` and each repo’s `coordinator` carry a coordinator observation. Null means
  no control (parked or watch-only); older readers can omit these fields. The observation
  includes `status` (missing, offline, trouble, choose, live or ended), `version`,
  opaque checkout `group`, `launch_enabled`, `candidates`, `covered` and `warning`.
  A live observation has an `address`, an ended one has `ended` (address, exit and
  millisecond time), and trouble includes `reason`. Coverage is never a focus target.
- `go` carries `id`, `title`, `priority`, `blocked_by`, `progress`, nullable `hold`
  and `approved_by` (null for a decision, otherwise the granting ticket ID).
- `pulls` carries `number`, `title`, `url`, `isDraft`, `headRefName`, `baseRefName`,
  `headRefOid`, `body`, `createdAt`, `mergeable`, `statusCheckRollup`, `files`,
  `image_version`, `approval_version` and `approved`. Only `approval_version:1`
  identifies the selected checkout's v1 verdict for this open URL and head.
  Missing or stale receipts give false. Invalid or unreadable receipts give null.
  Without the marker, show approval unknown even for a legacy true. This is a
  display value, never merge evidence. No review is submitted.

`overview` accepts an optional `lookup` array of action IDs. An unknown major
returns `{"error":"unsupported","supported":[1]}`. The command refuses oversized
replies (8,000,000 bytes or more) rather than returning a partial list. `next` is
always null. `store` is the installation ID. `receipts` contains a full R12
result, including `v` and `store`, for each ID in order. IDs are 32 lowercase
hex digits. For example, an absent result is:

```json
{"v":1,"store":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","status":"absent"}
```

**Commands available now.** In the command above replace `snapshot` with
`act --owner` or `retire`. Pass separate arguments and one UTF-8 JSON object
on stdin. The machine name selects the route. The far docket finds its own config,
checkouts, Git identity, stores, credentials, tools and locks. No shell text,
window socket, raw file operations or direct `gh` calls from the sitting window.

Require a successful Herdr exit, child `code: 0`, no signal, no timeout or
truncation and one valid reply in decoded base64 stdout. A valid domain refusal
also exits zero. An invalid action reply means unknown outcome, not refusal.
Check the connection separately. Only diagnose missing or old docket from a
definite missing executable, unsupported command or version response.

**Ticket reads (v1).** An overview advertises `ticket_version:1`. Without
that marker keep Decisions available and ask for an update on Tickets.
`read:"tickets"` is an opt-in overview with the same
`lookup` and reply limit. Ordinary polling does not request ticket bodies or
walk document trees. Each `repos` project adds `sections.tickets`; `watch`
projects omit it. A missing section on a tracked project is not an empty list.
Keep failures separate and age retained rows from their last successful receipt.
Rows include the ticket body with notes, edges, far dates and idle basis,
work state and `documents` (null on listing failure). Each listed name has a
version bound to the checkout, ticket, name and text, or null for unavailable
text, including non-UTF-8 and files over 1 MiB.

To read a document, send `read:"detail"` with `v:1`, `store`, `project`,
`target` (ticket ID), `document` (listed name) and `version`. The far CLI checks
its configured repos, re-lists the drawer and opens beneath that checkout. A
changed version returns an error, not new text. The reply includes `v`, `store`,
`as_of`, `next:null` and `detail:{kind:"document",text,bytes:null,error}`.
Only one of text and error is non-null. No ticket write or owner assertion.

**Proposed extensions** (not yet available): other detail reads, cursors, global
limits and `notify`. Future example for a machine with no projects:

```json
{"v":1,"read":"overview","lookup":["a1"]}
```

```json
{"v":1,"store":"s1","as_of":"2026-12-14T15:00:00Z","config":"ok","projects":[],"requests":[],"global":{"limit":null,"running":0,"coordinator":null,"version":"g1"},"receipts":[{"id":"a1","status":"absent"}],"next":null}
```

`v` is the protocol major, not the binary version or a record revision. Reject
unsupported majors before any effect with `{"error":"unsupported","supported":[1]}`.
Allow extra reply fields, never guess missing required fields or unknown statuses.
`store` identifies the far installation's receipt history. Pin it after discovery.
A reset is not proof of absence. Check the store before reconciling any ID.
Nested receipts inherit `v` and `store` from the snapshot. Use opaque string IDs and versions, UTC times,
nonnegative counts and `null` for no configured limit. `config` is `ok`, `missing`
or `error` with a sibling `reason` on failure. Return explicit lookup results for
every requested ID. Missing results are unknown.

Return projects in config order as `{key,name,kind,version,sections}`. `key`
identifies the checkout, not a prefix or display name. `kind` is `repos` or
`watch`. Each named section has `{as_of,rows,error}`. Success has an array and
null error. Failure has null rows and a reason. Each actionable row carries
`{target,version}` alongside the display fields. Include versions for groups,
requests, limits, coordinator choices and Undo too.

| Section | Data the far docket supplies |
| --- | --- |
| Tickets | IDs, titles, bodies, status, priority, stages, notes, ages and their source, epic and dependency edges including foreign failures, document references and batch eligibility |
| Decisions | Full question cards and histories, options, asker and evidence, steps including owner holds, outcomes and links |
| Go and builds | Direct and inherited marks, readiness, blockers, holds, pickup, stalls, warnings, live labels, counts, limits and read health |
| Pulls | GitHub URL, number, title, dates, draft, branches, head OID, checks, conflicts, body, files, images, linked tickets, approval, send-back and delivery receipts |
| Contacts | Roles, candidates, coverage, current and ended addresses, launch capabilities, ambiguity and delivery failures |

Watch-only entries omit ticket data (22c). Requests carry the existing review
fields without probing a proposed checkout. Use `read:"detail"` with `project`,
`target` and `version` for a document, evidence, folder or image. Return the same
envelope with `detail:{kind,text,bytes,error}` instead of the overview lists.
Use text for listings and prose, base64 for images and null for unused fields.
For a pull image supply `store`, the project key, `target` (pull URL), `version`
(the row's `image_version` over URL, head and body) and `image` (the Markdown
image URL). The far side rechecks the open row and attachment before fetching
up to 4,000,000 bytes from GitHub. Only GitHub user attachments and files in
that same repository are supported. No local path or local GitHub fallback.
Resolve only references offered by the snapshot, under the far checkout's existing
containment rules. Never open a far path locally. Keep clipboard, web links,
theme and rendering here. Step links stay inside the reader.

Bound each encoded reply below Herdr's 8 MB output limit. Pass a non-null `next`
back as `cursor` with the same read. Bind pages to the same revision, reject
expired cursors and discard incomplete sets. Report oversized individual records
rather than silently cutting them off. A snapshot isn't a transaction across
GitHub, Git and Herdr. Don't run cleanup or send notices merely to preview data.
Keep the normal full refresh distinct from a preview. Only a full refresh may
retire an expired hold under the two-read main-checkout rule in 33a.

R11. (owner, docket-q-48dafb09591d4c08) `act` accepts one request like this. IDs below are
shortened examples. Generate a random 128-bit ID for each new intent.

```json
{"v":1,"store":"s1","id":"a1","project":"p1","target":"q1","version":"r7","op":"answer","args":{"write":"Use the second option."}}
```

`project` is the snapshot key, or null for global controls and pending requests.
`target` is the reviewed row or group key. `version` covers all reviewed inputs,
not the snapshot time. `args` is an object. Empty means `{}`. The following is
the complete proposed window vocabulary, not a public agent interface.
The first three rows, Send back and the two coordinator rows ship now. `docket remote act
--owner --json` requires that exact owner assertion and, except for the global
coordinator, a configured `repos` checkout. Send back also supports `watch`. For example:

```json
{"v":1,"store":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","project":"/projects/demo","target":"app-q-0123456789abcdef","version":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","op":"answer","args":{"write":"Use the second option."}}
```

Use the step ID as `target` and its entry in `step_versions` as `version`.
These are separate requests. For Done without a result, send `"args":{}`.

```json
{"v":1,"store":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","id":"cccccccccccccccccccccccccccccccc","project":"/projects/demo","target":"app-s-0123456789abcdef","version":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","op":"step_done","args":{"result":"Both pages look good."}}
```

```json
{"v":1,"store":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","id":"dddddddddddddddddddddddddddddddd","project":"/projects/demo","target":"app-s-abcdef0123456789","version":"abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789","op":"step_cannot_do","args":{"reason":"No access to the export."}}
```

`docket remote retire --json` accepts only the `v`, `store` and `id` fields
of that request. Malformed input, a missing owner assertion or the wrong
installation fails the command. A failed command never proves absence.

| `op` | `args` and far checks |
| --- | --- |
| `answer` | Exactly one of `{"accept":true}`, `{"pick":["key"]}` for one or more choices, `{"write":"text"}`. Validate kind, choices, ask, evidence, history and transition (16–21). Written text isn't acceptance. |
| `set_aside`, `need_evidence`, `reopen`, `resend_notice` | Empty. Check current card and legal transition. Resend only a saved notice, never a second answer. |
| `step_done`, `step_cannot_do` | Optional `result` string for Done, required nonblank `reason` for Cannot do. Require open step and exact hold timestamp. Save before retiring that hold in main (33). |
| `send_back`, `retry_send_back` | `{"url":"…","head":"…"}`. Target the pull URL and its `fix_version`. Recheck exact GitHub URL, head, open state, checks, conflicts and existing decision. Use 22c and 38. Retry only an undelivered or uncertain notice for that blocked head. |
| `mark_go`, `clear_go` | Empty. Check ticket, direct and inherited grants, descendants and Backlog consequences. Reopen and mark together where required (31, 36). |
| `batch_go` | `{"scope":"ready","ids":["…"]}`. Scope is `ready`, `epic` or `selected`. Recompute the exact preview and versions, refuse changed membership, publish all or roll back. |
| `still_wanted`, `park_ticket`, `bring_back`, `close_stale` | Empty except optional one-line `reason` for parking. Apply 34 and 36, including confirmation, approval, child and live-build guards. |
| `undo` | `{"receipt":"a1"}`. Only an eligible batch or triage receipt from this window. Compare saved bytes and mark times. Never overwrite later work. |
| `set_limit` | `{"limit":2}` or `{"limit":null}` to clear. Check scope and previous setting under the repo or global config lock. Zero is a limit. |
| `choose_coordinator` | `{"address":"t7"}`. Recheck the offered candidate, role and checkout before relabelling. |
| `start`, `resume`, `fresh` | Empty. Recheck route, role, history and launcher as in R13. |
| `add_repo`, `decline_repo` | Empty. Only on the owner's Review click for an existing configured installation. Compare the exact pending request. Add revalidates main checkout, prefix and count. See R14a. |

`--owner` asserts the role, not identity (32). Never infer authority from a
machine name, message or receipt. Owner decision docket-q-1b583f2a2b3d15ba:
keep Approve local. `approve_pull` is not supported. The window on that machine
alone publishes the v1 receipt for that URL and head, under Git common storage
for `repos` or user data for `watch`. No question, copying or remote writer.
The merge guard reads that machine's live verdict, never a cached approval or
an action ID. Paired proof is future work (docket-vbl).

The far card loads pictures on demand (docket-q-0752d70aef5aaaba). The snapshot
includes `sent_back` for this head and `fix_version` over the project kind, pull
and previous delivery. Send back publishes there under the head lock before
notifying there. It neither grants nor revokes approval. If publication cannot
be proved after interruption, the ID stays pending and is never replayed.

R12. (accepted as drafted, 2026-12-14) Use the same result object for `act` and snapshot
receipt lookups. For example:

```json
{"v":1,"store":"s1","id":"a1","status":"confirmed","at":"2026-12-14T15:00:03Z","version":"r8","notice":"failed","reason":"No coordinator"}
```

The current implementation omits `reason` on confirmation. It stores the
installation identity and one private file per ID under `docket/remote` in
the far user data directory. An installation lock serializes reservations and
retirements. Before publishing the question it saves the expected post-write
hash, time and notice. Recovery checks that hash and the history ID together;
without a match it leaves the request pending. It never repeats a notice.
`resend_notice` is a separate owner action against a saved notice. The sitting
window keeps drafts and exact unresolved requests in `far-answers.json` in its
state directory, keyed by Herdr identity, project and question.

`confirmed` requires far publication time and resulting version. `notice` is
`none`, `delivered`, `failed` or `unknown`. `refused` and `changed` require a
reason and guarantee no effect. `pending` means the far side cannot yet prove
an outcome. `absent` is lookup-only. A duplicate returns `status:"duplicate"`
and `original` containing the stored outcome. Never run its effects again.

- Reject malformed fields, unknown operations, wrong role, store or checkout,
  unsupported scope, unreadable inputs and ineligible targets. Reject reused IDs
  with different request content. Recompute the version under the same far writer
  locks as publication. On mismatch return `changed`, never silently rebase.
- Serialize by ID across commands. Persist a reservation bound to the full request
  digest before effects. Keep the far ID history outside Git across restarts,
  including removed marks, replaced limits and vanished rows. Never expire IDs
  into absence. Don't treat a matching value written by someone else as proof.
- Record completion with the write or recover it from durable operation-specific
  evidence. After a crash, if the far side cannot prove publication or rule it
  out, return `pending`. Never rerun a launch, label change, write or notice on
  that basis. An absent lookup can race an arriving command. Same-ID retries
  compete for one reservation.
- For an absent action whose target changed, `docket remote retire --json` takes
  `{"v":1,"store":"s1","id":"a1"}`. Under the same ID lock, return any existing
  outcome. Otherwise persist and return `changed` with reason `retired`. This
  closes the ID to all later commands without altering the target. A lost reply
  goes through lookup again. Never retire on an incomplete read.
- Publish before notifying. Report delivery independently, including uncertain
  delivery. Do not send private refusal reasons. Keep payloads out of logs.

### Coordinators and setup

R13. (owner, docket-4bo.7, docket-q-1a1ce4395d842616) Far coordinators start
through Herdr and run there. Focus shows the far terminal in this Herdr, in that
machine's space. Starting Herdr is never a recovery action.

R13a. (accepted as drafted, 2026-12-14) Apply 35, 37 and 43 separately per machine. One
global coordinator covers gaps there only. Distinguish missing from offline.
Separate far launch from desktop focus. The far launcher starts or resumes a
persistent labelled terminal without needing a far desktop. Return its address
in the confirmed result. Reobserve the role and checkout before focusing the
qualified address, for example `work_mac/t7`. Focus alone is navigation, never
a launch. On mismatch show the failure and refresh. Never substitute a local
terminal or start again after focus fails.

`act --owner` uses `target: "coordinator"`, the project key (null for global),
and the observation version. `choose_coordinator` takes `{"address":"t7"}`;
`start`, `resume` and `fresh` take `{}`. A confirmation adds the verified
`address`. Focus uses a new overview read, not an owner action. It checks the
machine identity, store, version and address before calling the local Herdr app.

R13b. (accepted as drafted, 2026-12-14) The open window tracks ready intervals and pull
outcomes per machine. Establish startup baselines once. A reconnect isn't a new
startup. Settle readiness only on consecutive complete reads (33a). For automatic
wakes use a separate bounded `docket remote notify --json` with the R11 envelope
without `--owner`, `op` of `ready`, `merged` or `closed` and the reviewed IDs
or URL in `args`. Revalidate readiness or GitHub outcome and far route before
sending. Use the same ID and result rules as R12. Preserve 22b, 22c and 33a delivery guards and catch-up. Suppress duplicate
wakes by interval, destination and subject. Never retry uncertain delivery.
Desktop alerts appear here and respect the selected machine's settings.

R14. (owner, docket-ftn, docket-q-e4e5f45593b17cce; deferred in docket-mko) Set up each machine on that
machine. No remote setup script is required. The reverse direction and the
macOS window are out of scope. Whole-project parking is deferred. Ticket
Backlog is not project parking. Don't decide parked pull visibility or running
build policy here.

R14a. (owner, docket-q-53a3f1ed8a2dc0b5) Remote Add stays off initially. Preserve Review for later requests on an already
configured machine only. Transporting Add needs an explicit amendment to the
window-only rule in docket-ir2. Until approved, keep it disabled remotely. No
bootstrap, general config editor or automation route for Add. If project parking
ships, apply docket-mko's picker, badge, notice, route and capacity exclusions
within each machine, not as connection failures.

## Acceptance and verification plan (proposal, needs owner)

1. Capture both widths, 658 and 1198, with the same project and pull on Local
   and `work_mac`. Identify the source and approval destination without switching.
   Show zero Go decisions with and without approved work. Compare a failed read,
   a filtered list, watch-only and All projects against R5.
2. Repeat the trial on comparable data. Record first useful paint, refresh median,
   worst and failures for 21 reads against the prototype's 884 ms median and
   1,151 ms worst. Switch tabs during a read. Ask the owner to judge the result
   before considering a change signal. The trial didn't measure full parity.
3. Exercise every table pair with a fake transport and clock. Drop the link before
   submit, after publication and during refresh. Restart, rename, replace a machine,
   delay a reply and switch sessions. Check drafts, age, refusal and far time.
4. In disposable checkouts race retries, change each reviewed input and interrupt
   each publication phase. Inspect far records independently with docket. Require
   at most one effect per intent and no local repo edits. Include Undo, both pull
   kinds, failed delivery, stale launch addresses and unavailable receipt history.
5. Verify the far terminal's role and address in Herdr. Focus it here, disconnect
   and Retry. Check that no extra coordinator or Herdr starts and no notices cross
   machines. Verify the headless build without window dependencies.

Ask before widening owner access, copying records between machines, adding a
service or changing merge rules. Leave layout details and internal module names
to the builder.
