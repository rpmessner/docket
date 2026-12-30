---
id: docket-b0g
title: "Slot tests pass while foreman is connected"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #689"
---

## For you
docket's own tests pass whether or not foreman is connected on the machine running them.

## Why now
Since #686 (docket-m5b), seven `docket-cli` `slots` window tests fail with missing grants, or 0 instead of 1, while a real foreman is connected. That happened during the second foreman trial on 2026-12-29: docket-boo.17 and docket-boo.18 saw it on clean main c72a6777, while #685's head passed all 2,804 tests before the trial. The slot reader now calls `connect::connected()`, which checks `connect.lock` under `docket_platform::data_dir()`. The tests in `crates/docket-cli/tests/slots.rs` don't set `XDG_DATA_HOME`, so they read the machine's real lock. While foreman holds that lock, the tests hand their grants to foreman.

## Touches
- How the slot tests set up their data directory, and any other tests that reach `connect::connected()` or the connect ledger

## Leaves alone
- How docket routes grants to a connected foreman

## How to check
Hold `connect.lock` in the real data directory, as a connected foreman does, and run `cargo test -p docket-cli --test slots`. Every test passes. Without the lock, every test passes too.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
- 2026-12-29 user: [instruction 89fabc4be918] Question docket-q-188ee8885c0811e9 (another writer changed this worktree) no longer needs an answer: the owner set it aside, foreman is off, its agents have ended and this coordinator now owns the build. Withdraw it if docket allows, so it stops counting as waiting for the owner. If docket refuses because foreman filed it, say so on the ticket and leave it.
- 2026-12-29 user: [instruction 89fabc4be918 acting] coordinator t109m withdrawing docket-q-188ee8885c0811e9
- 2026-12-29 user: [instruction 89fabc4be918 done] docket question withdraw docket-q-188ee8885c0811e9 → status withdrawn
