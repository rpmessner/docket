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
| `finish` | The run is over. | run, outcome (`merged`, `done`, `stopped` or `failed`), summary, commit. `done` means the work needed no merge, such as research |

A `merge` ask names the pull request and its exact commit. If the owner's approval already covers that commit, docket answers at once. Foreman asks again whenever the commit changes, and merges only on an `approved` answer for the commit it is about to merge. An answer of `merged` says an approved head has already merged; it is not permission to merge again.

## Rules both sides rely on

1. **Docket names the run.** Every message carries that run ID.
2. **Messages can repeat safely.** Each has an ID, and the receiver acknowledges it. The sender repeats it until then. Handling the same ID twice changes nothing.
3. **Reconnecting is ordinary.** Foreman first sends `hello` with the version and the runs it knows. Docket replies with its open runs, then repeats anything not acknowledged. Neither side needs a repair step.
4. **A lost connection stops nothing.** Agents keep working, and docket shows the run as "not connected". It never starts that ticket again while the run is open.
5. **A refusal is data.** It has a fixed code (`unknown_run`, `not_allowed`, `out_of_date`, `invalid`, `unavailable`) and a sentence for people. Foreman acts only on the code.
6. **Nothing else counts as approval.** Text from an agent is never an answer.

## A run, as docket sees it

| From | Event | To |
|---|---|---|
| offered | first `progress` while still startable | working |
| offered | `finish` with `stopped` or `failed` | finished |
| working | `ask` | waiting |
| waiting | `answer` delivered | working |
| offered, working or waiting | owner stops it | stopping |
| working, waiting or stopping | `finish` | finished |

Any other pair is refused with `out_of_date` and changes nothing. A finished run frees its slot. `merged` and `done` close the ticket. `failed` and `stopped` leave it open and off the start list until the owner starts it again.

## What agents use

Agents don't speak this protocol or call docket for their run. Foreman gives them three commands of its own: `foreman stage`, `foreman ask` and `foreman done`. They work out which run they belong to from the terminal. The agent picks `question` or `pictures` when it asks; only foreman itself sends a `merge` ask. `foreman stage` refuses a stage the factory doesn't allow next, and names the ones it does. Child runs stay inside the one docket run. Which factory to run is foreman's own setting, so docket never sends it. This is part of foreman's design, but it is written here because it is the other place glue would grow.

## Keeping the two in step

- The messages are Rust types in `docket-wire`. `docket connect --schema` prints them as JSON Schema.
- One set of recorded conversations lives in docket. Docket's tests play foreman's side, and foreman's tests play docket's side from a copy pinned to a docket version.
- A new need becomes a field or a new `ask` kind. A seventh message needs the owner's yes. Unknown fields are ignored, and a version neither side shares is refused at `hello`.

## Left out

- Launching from docket's window, or controlling foreman from it, beyond Stop.
- Moving the old build records across. Builds on the old route finish there, and docket counts them against the same limit until they are gone.
- Runs on another machine through this machine's foreman. Each machine has its own.

## How we'll know it works

1. Approve a small ticket with no coordinator open. It starts, asks one question, gets the answer, waits for Approve, merges and closes.
2. Kill foreman in the middle of each state and restart it. Nothing starts twice, and no question or answer is lost.
3. Do the same to `docket connect`.
4. Push a new commit after Approve. Foreman can't merge it until the approval covers it.
5. Foreman's code calls no docket command except `docket connect`.

## Alternatives rejected

- **Separate commands with better JSON.** The order stays in the caller, which is what grew into scripts.
- **Foreman reads docket's files.** Every change to a file format breaks foreman.
- **A docket service on a port.** It adds something to install, secure and restart, for one local caller.
