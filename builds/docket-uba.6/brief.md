# Builder guide

You have one ticket. Read it, then decide how to do the work. This page replaces the older builder rules.

## Rules

1. Build only what the ticket asks. If something else needs doing, mention it when you finish.
2. Work only in your own worktree and branch. Stop only programs you started, by their process ID. Never touch another session's terminal or files.
3. If you need a decision from the owner, send it to your coordinator with `hc send <coordinator> "[<ticket> question] …"`, with your recommendation. The coordinator puts it on the docket board. Carry on with anything the answer can't change.
4. If the change is visible and the ticket has no approved picture or wording, make pictures and ask before you build it.
5. Commit your work. Don't push, open a pull request, merge or change ticket status.
6. If a guard refuses a command, don't work around it. Use the form it suggests or tell the coordinator.

## How to work

Your choice. Test what you change, and reproduce a bug before you fix it. Review your own diff, and use a skill, a second reader or a recording only when the work calls for it.

Run the tests for what you changed. Don't run the full checks: they run once, just before the merge. Run one heavy command at a time under `nice -n 19`, using at most a quarter of the processor cores.

## When you finish

Write a few lines to `builds/<ticket>/report.md` in the main checkout: what changed, what you tested, how to try it, and anything unfinished or uncertain. Link pictures of a visible change.

Send `[<ticket> report] <path>` to the coordinator and end your turn. You'll be woken if the full checks fail or the owner wants a change.

## This build

**Ticket:** docket-uba.6, "Window start after #705 grants slots to closed tickets" (bug, small). Read it with `docket show docket-uba.6` from the main checkout `~/dev/utils/docket`.
**Branch / worktree:** `fix/docket-uba.6-closed-grants` at `~/dev/utils/docket-worktrees/docket-uba.6-closed-grants`, from main faad4385.
**Report:** `~/dev/utils/docket/builds/docket-uba.6/report.md`.

**What happened.** At 03:56:15Z, seconds after the owner's window was restarted on main f0a9e26d (#705), one slot reading saw six skills tickets as startable with their old Go and granted them: sk-ax0.10 and .11 (resume) and sk-ax0.2 to .5 (new). The next reading, 2 seconds later, recorded them as `left`. All six are closed in the skills main checkout's working tree, but the closes weren't committed then, so origin/main and every skills worktree still showed them open with Go. The events are in `~/.local/share/docket/wait-history.jsonl`; grep for `03:56:1`. The 9424b46b window start at about 03:43Z granted nothing. A skills build in a worktree had been running docket commands since 03:52Z and produced only collision events. Skills has since committed those closes (skills PR 433), so the live repo no longer shows the case.

**Find the cause before you fix it.** The likeliest reader is something #705 added or changed: `crates/docket-cli/src/slots.rs` (about 300 lines), `board_events.rs` and `column_preview`, or the window's startup read, which may load ticket state from a committed copy (git HEAD, origin/main, a records branch or a worktree) instead of the main checkout's working tree. Confirm the real path with a scratch repo fixture before changing anything: a ticket closed in the working tree but open with Go in the committed copy. Then:
1. Write a test that fails on current main because that ticket gets a grant.
2. Fix it so slot readings take ticket state from the main checkout's working tree.
3. Show the test passing.

If the cause turns out to be something else, such as a worktree's docket command feeding the machine slot reading from its own tickets, fix that instead and say which one it was.

**Don't touch** board switching, the cutover record or the owner's live slot files. Use a private `XDG_DATA_HOME` for every scratch run, so nothing writes to `~/.local/share/docket`.

**Done when:** the new test fails on main and passes on the branch; `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` passes; and the full `scripts/gate.sh` passes with an empty private `XDG_DATA_HOME` (main is clean since #706). List every command you ran and its result in the report.

