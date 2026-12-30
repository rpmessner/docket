# Docket and foreman

Status: approved by the owner on 2026-12-27 (docket-q-b711fb46747610ed).

## Goal

Foreman opens one connection to docket and keeps it open. Six kinds of message cross it. Nobody writes a script between the two, because there is nothing left for one to do.

## Why

Today a build needs about twenty docket commands in the right order: find ready work, check slots, redeem a grant, claim the ticket, set stages, file questions, look for answers, check the approval. Each caller had to learn that order, so the order ended up in Python. The fix is to move it behind the interface.

## Who owns what

| Docket | Foreman |
|---|---|
| Tickets, approval, blockers, pauses and holds | The factory file, its stages and workers |
| Whether a build may start, and how many run at once | Agents, their terminals and their copies of the code |
| Questions, picture picks and pull request approvals | Which stage a run is in, and what happens next |
| Closing the ticket | Opening the pull request and merging it |

Docket never starts an agent. Foreman never reads ticket files, docket's settings or its database, and calls no other docket command.

## The connection

Foreman runs `docket connect` as a child process and exchanges one JSON message per line over its input and output. There is no background service, network port or window needed. One foreman connects per machine, and it covers every project there. A second one is refused.

### Docket sends

| Message | Meaning | Carries |
|---|---|---|
| `start` | Run this ticket now. Approval, blockers, pauses and slots are already settled. | run, ticket, title, body, project, checkout, base commit |
| `answer` | The owner answered what this run asked. | run, ask, outcome, text or chosen option, commit |
| `stop` | The owner wants this run to stop. | run, reason |

### Foreman sends

| Message | Meaning | Carries |
|---|---|---|
| `progress` | The run is in this stage. The first one claims the ticket. | run, stage (a path, because stages can nest), note |
| `ask` | The run needs the owner. | run, ask, kind (`question`, `pictures` or `merge`), content |
| `finish` | The run is over. | run, outcome (`merged`, `done`, `stopped` or `failed`), summary, commit, optional `after_merge`. `done` means the work needed no merge, such as research |

A `merge` ask names the pull request (`pull`) and its exact `commit`. If an existing approval rule covers that commit, docket answers at once. Foreman asks again whenever the commit changes and merges only on an `approved` answer for the exact head it pins at the forge. An answer of `merged` says an approved head has already merged; it is not permission to merge again.

- `checks` lists the gate commands that ran and passed at that commit. Omit it or send an empty list if there is no pass to report. Docket never runs these commands. It verifies the live pin, writes the same `builds/<ticket>/gate-results.json` draft as `pull record-gate`, and uses the pass for this verdict without waiting for a records merge. Ordinary pull verdicts still read committed evidence. Prototyping can approve without the owner when its gate passes. Production still waits for Approve, and a pass does not waive review, protected paths or one-way changes.
- `records: true` asks only for the existing `records_only` verdict in the run's tracked repository. The branch and records need not name the run's ticket. Docket uses the forge checks, not `checks` from Foreman; the two fields cannot be used together. It checks both sides of renames and refuses records for a ticket named by another open pull's branch or `Tickets:` line, including the run's own ticket. An open pull that does not qualify gets `unanswered`; a moved or closed head gets `out_of_date`. Docket does not move the card, retire holds or alter approval receipts. `records_only` never approves an ordinary work merge ask or authorizes `finish` with `merged`.
- Foreman runs the project's post-merge steps. For Docket's install, it reads `target` and `install` from `.agents/closeout.toml` at the merge commit. It fast-forwards the main checkout and runs `sh -c <install>` there under a 30-minute process-group timeout. It reports the command only on exit 0; the command itself installs and [relaunches the window](../coordinator.md#install-and-relaunch-the-owners-linux-window).
- In a `merged` finish, `after_merge` lists completed commands. Docket checks the work pull merged at the approved head and matches every known required command after trimming surrounding whitespace, in any order. If any are missing, even with an empty or omitted list, Docket refuses with `not_allowed`. The message ends with one `missing: ` line per command, followed on each line by that command as a JSON string. The run stays open; send a corrected `finish` with a new message ID and the same approved head. Projects with no known steps need not send the field. If a step fails, Foreman sends `failed` with the pin and reason, leaving the ticket open. An accepted `finish` is final; Foreman picks up the closure record in a later records round.

## Rules both sides rely on

1. **Docket names the run.** Every data frame carries that run ID.
2. **Messages can repeat safely.** Each data frame has an ID. The sender repeats it until the receiver acknowledges or refuses it. Handling the same ID twice changes nothing.
3. **Reconnecting is ordinary.** Foreman first sends `hello` with the version and the runs it knows. Docket replies with its open runs, then replays pending data frames as described below. Neither side needs a repair step.
4. **A lost connection stops nothing.** Agents keep working, and docket shows the run as "not connected". It never starts that ticket again while the run is open.
5. **A refusal is data.** Docket's refusals have a fixed code (`unknown_run`, `not_allowed`, `out_of_date`, `invalid`, `unavailable`) and a sentence for people. Foreman acts only on the code.
6. **Nothing else counts as approval.** Text from an agent is never an answer.

### Answers that do not approve

Setting a question aside sends `unanswered` with a note in `text` and no `commit`. Sending a pull request back sends `unanswered` to the merge ask for that head. `text` includes the owner comment, if any, and docket's reasons; `commit` is the full rejected head. This applies to both owner and automatic send-backs, even if the head has moved by delivery time. Neither answer gives permission to merge. After a fix, foreman asks again with a new ask ID and the full head.

When there is no pictured Design proposal, a current owner-written text answer on a Design ticket satisfies the pull-time Design check. It is not an Approve receipt. Pictured proposals, `Design: Specified` evidence and pre-start checks still work as before.

### Who gets a notice

While foreman is connected, it takes the first pass at grants it can use. Coordinators get no slot grant, question answer, approval or send-back notice for foreman's work. An open run keeps its route even while disconnected. Approve still saves the receipt for the reviewed commit. The run gets an answer to its pinned merge ask. Coordinator-run work keeps its usual notices.

If foreman disconnects before its first `progress`, docket warns the coordinator and keeps the offer open for reconnection. If foreman declines the offer, docket tells the coordinator that the run no longer holds a slot. An open ticket needs fresh Go before it can start again. Neither warning is an instruction to start the ticket.

## A run, as docket sees it

| From | Event | To |
|---|---|---|
| offered | first `progress` while still startable | working |
| offered | `finish` with `stopped` or `failed` | finished |
| working | `ask` | waiting |
| waiting | `answer` delivered | working |
| offered, working or waiting | owner stops it | stopping |
| offered, working, waiting or stopping | owner or coordinator ends the disconnected run | finished (`stopped`) |
| working, waiting or stopping | `finish` | finished |
| offered | foreman refuses `start` | finished (`failed`) |
| working, waiting or stopping | foreman refuses a duplicate `start` | unchanged |
| waiting | foreman refuses `answer` | waiting |
| stopping | foreman refuses `stop` | stopping |

Any other wire event is refused with `out_of_date` and changes nothing. A finished run frees its slot. `done` closes the ticket. `merged` closes it when no required post-merge step remains. `failed` and `stopped` leave it open and off the start list until the owner starts it again.

### Taking over a disconnected run

If foreman is gone for good and its workers have stopped, run `docket connect end <ticket> --reason <text>` from the ticket checkout in the owner or a coordinator's Herdr terminal. Docket refuses while foreman is connected. This ends the ledger run, not its workers. The ledger records the terminal, role, reason and time, and drops any messages still owed for that run. It doesn't change the ticket or its Go.

The coordinator can now run `docket slot ask <ticket> fix_round`. On reconnect, foreman doesn't see the ended run or get a new start for that ticket under the same Go.

### When foreman can't read a line

Foreman sends `{"type":"refusal","id":"<rejected ID>","reason":"schema"}` if it can read the ID. If it can't, it sends the line number instead: `{"type":"refusal","line":2,"reason":"unparseable"}`. Both `id` and `line` may be omitted or null. `line` counts every newline-ended line docket wrote on this connection, including blank and non-JSON lines. Docket's `hello` is line 1. A refusal has no ID of its own and is not acknowledged. If foreman supplies both locators, they must name the same frame. An unmatched refusal changes nothing.

The connection version is 2. Foreman sends refusals only if docket's `hello` advertises version 2 or later. To reject that hello's version, foreman sends `{"type":"refusal","reason":"unsupported_version"}`; docket records the reason and ends the connection. It does not change open runs or free their slots.

- `start`: docket stops sending the offer. If the run is still `offered`, docket marks it failed and frees its slot. Otherwise, the run keeps its state and slot.
- `answer`: the run stays waiting, holding its slot. Docket does not send the answer again on this connection. After each new hello it sends the answer once until foreman acknowledges it. A fix on either side may make it readable.
- `stop`: docket stops sending the frame, including after reconnect. The run stays stopping and holds its slot until foreman sends `finish`. A reconnecting foreman can see `stopping` in docket's hello.

`docket show <ticket> --json` shows the latest recorded refusal in `foreman.refusal`. A refused `hello` appears on open runs until the next connection.

## What agents use

Agents don't speak this protocol or call docket for their run. Foreman gives them three commands of its own: `foreman stage`, `foreman ask` and `foreman done`. They work out which run they belong to from the terminal. The agent picks `question` or `pictures` when it asks; only foreman itself sends a `merge` ask. `foreman stage` refuses a stage the factory doesn't allow next, and names the ones it does. Child runs stay inside the one docket run. Which factory to run is foreman's own setting, so docket never sends it. This is part of foreman's design, but it is written here because it is the other place glue would grow.

## Keeping the two in step

- The messages are Rust types in `docket-wire`. `docket connect --schema` prints them as JSON Schema.
- One set of recorded conversations lives in docket. Docket's tests play foreman's side, and foreman's tests play docket's side from a copy pinned to a docket version.
- A new need becomes a field or a new `ask` kind. A seventh message needs the owner's yes. Unknown fields are ignored, and a version neither side shares is refused at `hello`. Deploy Docket with `checks`, `records` and `after_merge` support before enabling those fields in Foreman. Version 2 alone does not advertise them.

## Left out

- Launching from docket's window, or controlling foreman from it, beyond Stop.
- Moving the old build records across. Builds on the old route finish there, and docket counts them against the same limit until they are gone.
- Runs on another machine through this machine's foreman. Each machine has its own.

## How we'll know it works

1. Approve a small ticket with no coordinator open. It starts, asks one question, gets the answer, waits for Approve, merges and closes.
2. Kill foreman in the middle of each state and restart it. Nothing starts twice, and no question or answer is lost. If the run is ended for manual takeover instead, the slot ask is accepted and reconnect doesn't restart it.
3. Do the same to `docket connect`.
4. Push a new commit after Approve. Foreman can't merge it until the approval covers it.
5. Foreman's code calls no docket command except `docket connect`.

## Alternatives rejected

- **Separate commands with better JSON.** The order stays in the caller, which is what grew into scripts.
- **Foreman reads docket's files.** Every change to a file format breaks foreman.
- **A docket service on a port.** It adds something to install, secure and restart, for one local caller.
