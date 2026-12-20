---
id: docket-11u
title: "A killed docket writer leaves the write lock behind and blocks every write"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 452."
stage: "end"
---

## For you
A docket write that's killed partway (a hook timeout, a killed terminal, a panic) never leaves the repository locked: the next writer either never finds a leftover lock or can tell it's stale and recover, and docket names the stuck lock with a safe way to clear it.

## Why now
skills' .git/.docket-write-lock and .foreman-write-lock were left as empty directories at 20:28:43 (both made in the same nanosecond by one writer), and every docket write in skills then failed with 'File exists (os error 17)' while no writer was running. Likely also what sk-xr6.19 hit. with_write_lock (repository/write.rs) takes the locks with create_dir and removes them only on a normal return: no drop guard, no owner or stale check, and no recovery verb.

## Touches
docket-core's write lock: release on every exit path (a guard, so panics release too), and record an owner (pid and start time) so a later writer can tell a dead writer's lock from a live one. A clear error naming the lock, and a recovery path (automatic for a provably dead owner, or a 'docket unlock' that refuses while the owner lives).

## Leaves alone
Lock order and the foreman name (docket-m5x removes it).

## How to check
A writer killed mid-operation (SIGKILL in a test): the next write succeeds or reports the stale lock and recovers. A panicking operation releases the lock. A live writer's lock is never removed.

## Risk or cost
Small; every docket write goes through it. Recovery must never break a live writer's lock.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-19 user: 2026-12-19 owner-chat (skills t2km): happened again. The owner approved a PR in the window; skills/.git/.docket-write-lock and .foreman-write-lock were created at 20:28:43, and the window was relaunched at 20:28:44 (new docket ui pid, install receipt 20:28). Both lock dirs stayed behind with no docket process holding them, and every write in the window failed with 'Another write has locked this repo'. Owner-chat removed the two empty dirs with rmdir at about 20:31; the approval was not saved (only #246 shows owner_approved). A relaunch or install that kills the window mid-write is enough to trigger it.
- 2026-12-19 user: [instruction 7ccc6e3778a5] From skills owner-chat t2km, at the owner request: "sounds like a race condition the docket coordinator should be made aware of". The race: the owner approved a skills PR in the window; the write took skills/.git/.docket-write-lock and .foreman-write-lock at 20:28:43, the window relaunched at 20:28:44 (docket install, receipt 20:28) and killed the write mid-way, and the lock dirs stayed behind. Every window write then failed with "Another write has locked this repo" until owner-chat removed the two empty dirs at about 20:31; the approval was lost. So an install or window restart during any write leaves the repo locked. Please weigh this in docket-11u (stale-lock recovery) and in how installs restart the window (wait for, or refuse during, an in-flight write). Go is the owner's to set.
- 2026-12-19 user: Update from skills: the locks cleared on their own about two minutes later and nothing was killed, so this may be a long hold rather than a leak. Around 20:28:43, sync-main.py's docket reads and concurrent 'docket pull show' calls overlapped. Check whether any command holds the write lock across network calls (gh), and make the 'File exists' error name the holder (pid, command, age) so a waiter can tell long from dead. Keep the dead-writer recovery too.
- 2026-12-19 user: Correction to my earlier note: not a long hold. Per owner-chat's instruction 7ccc6e3778a5, the docket coordinator's window relaunch after an install (20:28:44) killed the window mid-write, one second after the owner's approval took the locks; owner-chat cleared the leaked dirs at about 20:31 (which is why skills found them gone) and the approval was lost. Process fix done now: docs/coordinator.md step 5 waits for no registered project's write lock before ending the window. The ticket still needs the code side: release on every exit path, a stale-lock check with the holder named, and a window shutdown that finishes or refuses mid-write.
- 2026-12-19 user: [instruction 7ccc6e3778a5 acting] Applying the process fix to the coordinator's relaunch step and correcting docket-11u.
- 2026-12-19 user: [instruction 7ccc6e3778a5 done] docs/coordinator.md step 5 now waits for no registered project's write lock before ending the window; docket-11u notes corrected and it is queued for its code fix; owner-chat and skills told.
