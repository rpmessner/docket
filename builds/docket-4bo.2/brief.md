# Brief: docket-4bo.2 — Which parts of the docket window assume the repo is on this machine?

## Standing rules
- You are a research session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Read-only: change no file in any repo. Your only output is the report file below. Start no child agents.
- Never push, commit, open a PR or merge. Open no windows.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Send only to your coordinator. Never run `hc` with XDG_RUNTIME_DIR changed.
- If a safety hook refuses a command, do not work around it: report it to the coordinator.
- A question goes to the coordinator: `hc send t1 "[docket-4bo.2 question] <question, options and recommendation>"`. Then wait; silence is not an answer.
- Write your report to ~/dev/utils/docket/builds/docket-4bo.2/report.md with your file tool. Then run `hc send t1 "[docket-4bo.2 report] ~/dev/utils/docket/builds/docket-4bo.2/report.md"`.
- The docket repo is public: no personal name, host name, address or user name in the report.

## Goal
The list of seams a remote docket window must cross. The plan: a docket window on this machine shows another machine's repos, questions, pull requests and coordinators, with every read and write carried out by the far machine's own docket, reached only through Herdr. The ticket is `docket show docket-4bo.2` in ~/dev/utils/docket; the plan is `docket show docket-4bo`.

## Read
The code in this folder (the integration branch, commit 25441be or later): `crates/docket-window`, `crates/docket-core`, `crates/docket-platform`, `crates/docket-wire`, `crates/docket-cli`; `docs/specs/docket.md`, `docs/platform.md`, README.md. Do not rely on memory of how it worked: several things moved this week (questions and steps now live in the clone store under the Git folder; pull request reads moved into core; coordinator observation reads Herdr labels).

## Inventory
Every place the window, or a command the window runs, touches something local. Group by kind:
- reads of repo files (tickets, documents, specs), of the clone store (Go, holds, questions, steps, build limit), of user config and window state, of the user data folder (approvals, sent-back records);
- writes to each of those;
- file watches and what triggers a reload;
- processes it starts: `gh`, `git`, `hc`, the coordinator launcher, anything else;
- Herdr reads (terminals, labels, builds) and sends (notices to coordinators);
- desktop integration (notifications, opening links, window control).

For each entry give: file and function; read, write, watch or run; how often (per frame, per reload, per click); and whether the docket command line already offers the same thing as a command with JSON output (name the command) or not.

## Then
- A table: window feature (Board, List, Graph, Timeline, Backlog, Questions, Your steps, Pull requests, Go, Answered, coordinator controls, status line) against what it needs from the far machine.
- Which seams already exist as a clean boundary a remote implementation could sit behind, and which are spread through view code.
- What `docket ui state` and `docket ui events` already carry, since a far docket could produce the same shapes.

## Report back
At the report path: the inventory, the table, the boundaries, then "What this means for the remote window" in at most ten lines and "Not known". Then send the path.
