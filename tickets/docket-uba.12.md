---
id: docket-uba.12
title: "Docket installs itself and reopens the window in a foreman run"
type: feature
status: closed
priority: 2
parent: docket-uba
blocked_by: []
related: ["fm-2hj"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-30
close_reason: "Merged in #715"
---

## For you
When foreman merges docket work, docket installs itself and reopens your window on the new version, with no coordinator. Your window is never stopped in the middle of saving an answer.

## Why now
Foreman replaces the coordinators first (instruction 7f8ff3e48a15). Today no project declares an install step, so foreman would merge docket work and install nothing. The window relaunch in `docs/coordinator.md` is done by hand.

## Touches
- `.agents/closeout.toml` (protected path, needs the owner's Approve): `target` and `install`, with one exact install command agreed with foreman's coordinator. Foreman runs it with `sh -c` in the fast-forwarded main checkout under a 30-minute process-group timeout, and reports it in `finish.after_merge` only on exit 0.
- A docket command in Rust, run by that install line after the binary is replaced, that relaunches the window the way `docs/coordinator.md` describes:
  - wait while any registered project's `.git/.docket-write-lock` exists, and check again just before stopping the verified window PID;
  - start the new window detached from the caller's process group and session (it must survive the timeout and not hold the command open), on the owner's Docket workspace, without taking focus;
  - confirm `docket ui state` reports a new PID and `source_sha` equal to the installed commit;
  - publish the install receipt;
  - exit 0 only then, non-zero with a reason otherwise, and return promptly.
- The `not_allowed` refusal of a `finish` missing after-merge commands ends with one line per missing command: `missing: ` followed by the command as a JSON string. A corrected `finish` (new frame ID, same approved head) is still accepted after a refusal.
- `docs/coordinator.md`, `docs/specs/foreman.md` and the recorded conversations.

## Leaves alone
The six messages. Exact-commit merge approval. Who can approve. No new script: `scripts/install.py` stays as it is.

## How to check
- Against a scratch window (never the owner's), with a write lock held: the command waits, then relaunches once the lock goes away. The new window survives killing the caller's process group, and `ui state` shows the new commit.
- With no window running, or a window that fails to come up at the new commit, the command exits non-zero with a reason.
- A `finish` missing `task install` (or the agreed command) is refused with a `missing: "<command>"` line, and the corrected finish closes the ticket.
- `docket pull show` on a pull request touching `.agents/closeout.toml` still needs the owner's Approve.

## Risk or cost
Medium. A failed relaunch leaves the owner without a window until the next run, so the command must fail loudly and leave the old window running when it can't verify the new one.

## Visual change
No

## Notes
- 2026-12-30 user: Also in scope (foreman instruction dd0da79179ac, agreed with t109g): a merged finish with absent or empty after_merge, in a project where docket knows after-merge steps, gets the same not_allowed refusal with missing: lines instead of the old Review handoff. Projects with no known steps finish as today.
